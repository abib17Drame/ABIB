// SPDX-License-Identifier: GPL-2.0-only
// Compte ce que chaque application envoie, et coupe celles qu'on a coupées.
// Lit la taille du paquet et l'adresse de destination, rien de son contenu (TEM-009).
#include <linux/bpf.h>
#include <linux/if_ether.h>
#include <bpf/bpf_endian.h>
#include <bpf/bpf_helpers.h>

#define LAISSER 1
#define JETER 0
#define BOUCLE 1 // l'interface « lo » a toujours ce rang
#define SYSTEME 0
#define REPOS_NS 400000000ULL
#define TOUJOURS (~0ULL)
#define PERSONNE 1000
#define HORS_UNITE (1ULL << 62)

#define TABLE(nom, genre, taille, cle, valeur)        \
	struct {                                      \
		__uint(type, genre);                  \
		__uint(max_entries, taille);          \
		__type(key, cle);                     \
		__type(value, valeur);                \
		__uint(pinning, LIBBPF_PIN_BY_NAME);  \
	} nom SEC(".maps")

struct destination {
	__u64 application;
	__u8 adresse[16];
};

struct regle {
	__u64 prudence; // fin de la dernière coupure : jusque-là, une application inconnue attend
	__u64 tout;     // 1 : plus rien ne sort, pour personne
	__u64 appel;    // dernier réveil du service
};

// Clé : identifiant du cgroup de l'application. SYSTEME pour ce qui n'en est pas une.
TABLE(envois, BPF_MAP_TYPE_LRU_HASH, 4096, __u64, __u64);
TABLE(destinations, BPF_MAP_TYPE_LRU_HASH, 16384, struct destination, __u64);
// Fin de la coupure en temps du noyau, TOUJOURS sinon.
TABLE(coupures, BPF_MAP_TYPE_HASH, 4096, __u64, __u64);
TABLE(connus, BPF_MAP_TYPE_LRU_HASH, 8192, __u64, __u64);
TABLE(regles, BPF_MAP_TYPE_ARRAY, 1, __u32, struct regle);

struct {
	__uint(type, BPF_MAP_TYPE_RINGBUF);
	__uint(max_entries, 65536);
	__uint(pinning, LIBBPF_PIN_BY_NAME);
} appels SEC(".maps");

const volatile __u32 PROFONDEUR = 5;

static __always_inline void appeler(struct regle *r, __u64 maintenant, __u64 id, int presse)
{
	// Le service dort tant que rien ne sort. Un réveil par demi-seconde au plus, sauf inconnu.
	if (!presse && maintenant - r->appel < REPOS_NS)
		return;
	r->appel = maintenant;
	bpf_ringbuf_output(&appels, &id, sizeof(id), 0);
}

// Rend 0 si le paquet doit être jeté.
static __always_inline int permis(struct __sk_buff *paquet, struct regle *r, __u64 id, __u64 maintenant)
{
	if (r->tout && paquet->ifindex != BOUCLE)
		return 0;
	if (id == SYSTEME)
		return 1;
	__u64 *fin = bpf_map_lookup_elem(&coupures, &id);
	if (fin && maintenant < *fin)
		return 0;
	if (bpf_map_lookup_elem(&connus, &id))
		return 1;
	// Une relance d'application coupée a un nouvel identifiant. Tant que le service ne l'a pas
	// reconnue, elle attend, même si le service est mort (TEM-011).
	int attend = maintenant < r->prudence;
	appeler(r, maintenant, id, attend);
	return !attend;
}

// L'ancêtre, pas le cgroup du processus : un enfant renommé reste à son application (TEM-010).
#define APPLICATION(paquet) bpf_skb_ancestor_cgroup_id(paquet, PROFONDEUR)

SEC("cgroup_skb/egress")
int sortie(struct __sk_buff *paquet)
{
	__u32 zero = 0;
	struct regle *r = bpf_map_lookup_elem(&regles, &zero);
	if (!r)
		return LAISSER;
	__u64 id = APPLICATION(paquet), maintenant = bpf_ktime_get_boot_ns(), taille = paquet->len;
	if (!permis(paquet, r, id, maintenant))
		return JETER;
	// Ce qui reste dans la machine ne sort pas.
	if (paquet->ifindex == BOUCLE)
		return LAISSER;

	// Hors d'une unité, comme une connexion à distance : le compte reste celui de la personne, pas le système.
	__u64 qui = id;
	if (id == SYSTEME) {
		__u32 compte = bpf_get_socket_uid(paquet);
		if (compte >= PERSONNE && compte < 65534)
			qui = HORS_UNITE | compte;
	}
	__u64 *total = bpf_map_lookup_elem(&envois, &qui);
	if (total)
		__sync_fetch_and_add(total, taille);
	else
		bpf_map_update_elem(&envois, &qui, &taille, BPF_ANY);

	struct destination vers = {.application = qui};
	long lu = -1;
	if (paquet->protocol == bpf_htons(ETH_P_IP)) {
		// La forme « ::ffff:a.b.c.d ».
		vers.adresse[10] = vers.adresse[11] = 0xff;
		lu = bpf_skb_load_bytes(paquet, 16, vers.adresse + 12, 4);
	} else if (paquet->protocol == bpf_htons(ETH_P_IPV6)) {
		lu = bpf_skb_load_bytes(paquet, 24, vers.adresse, 16);
	}
	if (!lu) {
		__u64 *la = bpf_map_lookup_elem(&destinations, &vers);
		if (la)
			__sync_fetch_and_add(la, taille);
		else
			bpf_map_update_elem(&destinations, &vers, &taille, BPF_ANY);
	}
	appeler(r, maintenant, id, 0);
	return LAISSER;
}

SEC("cgroup_skb/ingress")
int entree(struct __sk_buff *paquet)
{
	__u32 zero = 0;
	struct regle *r = bpf_map_lookup_elem(&regles, &zero);
	if (!r)
		return LAISSER;
	return permis(paquet, r, APPLICATION(paquet), bpf_ktime_get_boot_ns()) ? LAISSER : JETER;
}

char LICENCE[] SEC("license") = "GPL";
