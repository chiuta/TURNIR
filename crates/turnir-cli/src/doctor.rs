//! Verificare înainte de turneu: ce ar merge prost în ziua evenimentului.

use std::net::TcpListener;

pub struct Check {
    pub ok: bool,
    pub text: String,
}

fn c(ok: bool, text: impl Into<String>) -> Check {
    Check {
        ok,
        text: text.into(),
    }
}

pub fn run(port: u16, key_given: bool) -> Vec<Check> {
    let mut v = Vec::new();
    v.push(match TcpListener::bind(("0.0.0.0", port)) {
        Ok(_) => c(true, format!("Portul {port} este liber.")),
        Err(e) => c(
            false,
            format!("Portul {port} nu poate fi deschis ({e}); alege altul cu --port."),
        ),
    });
    v.push(match crate::server::lan_ip() {
        Some(ip) => c(true, format!("Adresa în rețeaua locală: {ip}. Telefonii intră pe http://{ip}:{port}/joc, pe aceeași rețea Wi-Fi.")),
        None => c(false, "Nu găsesc o adresă de rețea locală: fără Wi-Fi sau cablu, doar acest calculator poate intra."),
    });
    let now = crate::server::now();
    v.push(if now > 1_767_225_600 {
        c(true, "Ceasul calculatorului pare corect (programul și limitele manșelor se bazează pe el).")
    } else {
        c(false, "Ceasul calculatorului pare greșit (înainte de 2026); orele programului și limitele manșelor ar ieși greșit.")
    });
    let probe = std::env::temp_dir().join(format!("turnir-doctor-{}", std::process::id()));
    v.push(
        match std::fs::write(&probe, b"ok").and_then(|_| std::fs::remove_file(&probe)) {
            Ok(()) => c(
                true,
                "Se poate scrie în folderul temporar (turneul se salvează la fiecare schimbare).",
            ),
            Err(e) => c(false, format!("Nu se poate scrie pe disc: {e}.")),
        },
    );
    v.push(if key_given {
        c(true, "Cheia de semnare este dată: jurnalul va fi semnat la fiecare salvare.")
    } else {
        c(false, "Nicio cheie de semnare (--key sau TURNIR_KEY): jurnalul nu va fi semnat. Creează una cu `turnir keygen`.")
    });
    v.push(c(
        false,
        "Serverul nu folosește HTTPS: ține linkul de arbitru doar pentru tine și nu-l trimite pe canale publice.",
    ));
    v
}

pub fn print(checks: &[Check]) -> bool {
    let mut all = true;
    for k in checks {
        println!("[{}] {}", if k.ok { "ok" } else { "!" }, k.text);
        all &= k.ok;
    }
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn busy_port_is_reported() {
        let l = std::net::TcpListener::bind("0.0.0.0:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let r = super::run(port, true);
        assert!(!r[0].ok);
        drop(l);
        assert!(super::run(port, true)[0].ok);
    }
}
