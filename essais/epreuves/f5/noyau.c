// SPDX-License-Identifier: GPL-2.0-only
// Épreuve F5 : compte ce que chaque application envoie, et coupe celles qu'on a coupées.
// Lit la taille du paquet et rien de son contenu (TEM-009).
#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>

#define LAISSER 1
#define JETER 0

struct envoi {
	__u64 octets;
	__u64 paquets;
	__u64 dernier_ns;
};

// Clé : identifiant du cgroup de l'application, à la profondeur donnée au chargement.
struct {
	__uint(type, BPF_MAP_TYPE_LRU_HASH);
	__uint(max_entries, 4096);
	__type(key, __u64);
	__type(value, struct envoi);
	__uint(pinning, LIBBPF_PIN_BY_NAME);
} envois SEC(".maps");

// Valeur : fin de la coupure en temps du noyau, 0 pour « jusqu'à nouvel ordre ».
struct {
	__uint(type, BPF_MAP_TYPE_HASH);
	__uint(max_entries, 1024);
	__type(key, __u64);
	__type(value, __u64);
	__uint(pinning, LIBBPF_PIN_BY_NAME);
} coupures SEC(".maps");

const volatile __u32 PROFONDEUR = 1;

static __always_inline __u64 application(struct __sk_buff *paquet)
{
	// L'ancêtre, pas le cgroup du processus : un enfant renommé reste à son application (TEM-010).
	__u64 id = bpf_skb_ancestor_cgroup_id(paquet, PROFONDEUR);
	return id ? id : bpf_skb_cgroup_id(paquet);
}

static __always_inline int coupee(__u64 id)
{
	__u64 *fin = bpf_map_lookup_elem(&coupures, &id);
	return fin && (*fin == 0 || bpf_ktime_get_boot_ns() < *fin);
}

SEC("cgroup_skb/egress")
int sortie(struct __sk_buff *paquet)
{
	__u64 id = application(paquet);
	if (coupee(id))
		return JETER;
	struct envoi *e = bpf_map_lookup_elem(&envois, &id);
	if (!e) {
		struct envoi vide = {};
		bpf_map_update_elem(&envois, &id, &vide, BPF_NOEXIST);
		e = bpf_map_lookup_elem(&envois, &id);
		if (!e)
			return LAISSER;
	}
	__sync_fetch_and_add(&e->octets, paquet->len);
	__sync_fetch_and_add(&e->paquets, paquet->gso_segs ? paquet->gso_segs : 1);
	e->dernier_ns = bpf_ktime_get_boot_ns();
	return LAISSER;
}

SEC("cgroup_skb/ingress")
int entree(struct __sk_buff *paquet)
{
	return coupee(application(paquet)) ? JETER : LAISSER;
}

char LICENCE[] SEC("license") = "GPL";
