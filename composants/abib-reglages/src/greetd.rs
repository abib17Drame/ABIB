// SPDX-License-Identifier: GPL-3.0-or-later
//! Ouvre la première session. L'accueil parle à `greetd` comme un écran de connexion : le mot de passe passe par
//! PAM, donc le trousseau s'ouvre avec la session (CPT-012).
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use serde_json::{Value, json};

const MAX: usize = 65_536;

fn dire(voie: &mut (impl Read + Write), demande: &Value) -> Result<Value, String> {
    let texte = demande.to_string();
    let taille = u32::try_from(texte.len()).map_err(|e| e.to_string())?;
    // Une longueur dans l'ordre de la machine, puis le message : greetd-ipc(7).
    voie.write_all(&[&taille.to_ne_bytes(), texte.as_bytes()].concat()).map_err(|e| e.to_string())?;
    let mut taille = [0; 4];
    voie.read_exact(&mut taille).map_err(|e| e.to_string())?;
    let taille = usize::try_from(u32::from_ne_bytes(taille)).map_err(|e| e.to_string())?;
    if taille > MAX {
        return Err("réponse trop longue".into());
    }
    let mut corps = vec![0; taille];
    voie.read_exact(&mut corps).map_err(|e| e.to_string())?;
    serde_json::from_slice(&corps).map_err(|e| e.to_string())
}

fn lu<'a>(reponse: &'a Value, champ: &str) -> &'a str {
    reponse.get(champ).and_then(Value::as_str).unwrap_or_default()
}

fn dialogue(
    voie: &mut (impl Read + Write),
    compte: &str,
    passe: &str,
    environnement: &[String],
) -> Result<(), String> {
    let mut reponse = dire(voie, &json!({ "type": "create_session", "username": compte }))?;
    // PAM pose une question, ou dit une phrase qu'il faut accuser.
    for _ in 0..8 {
        match lu(&reponse, "type") {
            "success" => {
                let session = json!({ "type": "start_session", "cmd": ["/usr/libexec/abib-session"], "env": environnement });
                let fin = dire(voie, &session)?;
                return if lu(&fin, "type") == "success" { Ok(()) } else { Err("session refusée".into()) };
            }
            "auth_message" => {
                let mot = (lu(&reponse, "auth_message_type") == "secret").then_some(passe);
                reponse = dire(voie, &json!({ "type": "post_auth_message_response", "response": mot }))?;
            }
            _ => break,
        }
    }
    #[expect(clippy::let_underscore_must_use, reason = "la connexion est déjà refusée")]
    let _ = dire(voie, &json!({ "type": "cancel_session" }));
    Err("connexion refusée".into())
}

/// La session s'ouvre quand l'accueil se ferme.
pub(crate) fn ouvrir(compte: &str, passe: &str, environnement: &[String]) -> Result<(), String> {
    let prise = std::env::var_os("GREETD_SOCK").ok_or("greetd absent")?;
    let mut voie = UnixStream::connect(prise).map_err(|e| e.to_string())?;
    dialogue(&mut voie, compte, passe, environnement)
}

#[cfg(test)]
mod essais {
    use super::*;

    fn faux(reponses: &'static [&'static str]) -> (UnixStream, std::thread::JoinHandle<Vec<Value>>) {
        let (ici, mut la) = UnixStream::pair().unwrap();
        let fil = std::thread::spawn(move || {
            let mut recus = Vec::new();
            for r in reponses {
                let mut taille = [0; 4];
                la.read_exact(&mut taille).unwrap();
                let mut corps = vec![0; u32::from_ne_bytes(taille) as usize];
                la.read_exact(&mut corps).unwrap();
                recus.push(serde_json::from_slice(&corps).unwrap());
                la.write_all(&u32::try_from(r.len()).unwrap().to_ne_bytes()).unwrap();
                la.write_all(r.as_bytes()).unwrap();
            }
            recus
        });
        (ici, fil)
    }

    #[test]
    fn la_session_s_ouvre_apres_la_question_de_pam() {
        let (mut ici, fil) = faux(&[
            r#"{"type":"auth_message","auth_message_type":"secret","auth_message":"Password:"}"#,
            r#"{"type":"auth_message","auth_message_type":"info","auth_message":"Bienvenue"}"#,
            r#"{"type":"success"}"#,
            r#"{"type":"success"}"#,
        ]);
        assert_eq!(dialogue(&mut ici, "awa", "secret é", &["A=b".into()]), Ok(()));
        let recus = fil.join().unwrap();
        assert_eq!(recus[0]["username"], "awa");
        assert_eq!(recus[1]["response"], "secret é");
        assert_eq!(recus[2]["response"], Value::Null);
        assert_eq!(recus[3]["cmd"][0], "/usr/libexec/abib-session");
    }

    #[test]
    fn un_refus_annule_la_session_commencee() {
        let (mut ici, fil) = faux(&[
            r#"{"type":"error","error_type":"auth_error","description":"x"}"#,
            r#"{"type":"success"}"#,
        ]);
        assert!(dialogue(&mut ici, "awa", "x", &[]).is_err());
        assert_eq!(fil.join().unwrap()[1]["type"], "cancel_session");
    }
}
