//! `turnir check-update`: întreabă GitHub, numai la cererea utilizatorului, dacă există o versiune
//! mai nouă. Nu descarcă și nu instalează nimic. Cererea o face programul `curl` al sistemului,
//! deci TURNIR nu are nevoie de nicio bibliotecă de HTTPS.

use serde_json::Value;
use std::cmp::Ordering;
use std::process::Command;

const API: &str = "https://api.github.com/repos/chiuta/TURNIR";
const RELEASES: &str = "https://github.com/chiuta/TURNIR/releases";

/// O versiune: numerele (fără zerourile de la coadă) și părțile de pre-lansare.
#[derive(Debug, PartialEq, Eq)]
struct Version {
    core: Vec<u64>,
    pre: Vec<Ident>,
}

/// O parte de pre-lansare. Ca în SemVer, numerele vin înaintea textelor.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    Num(u64),
    Text(String),
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core.cmp(&other.core).then_with(|| {
            // Versiunea finală este mai nouă decât orice pre-lansare a ei.
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (false, false) => self.pre.cmp(&other.pre),
                (a, b) => a.cmp(&b),
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Citește o etichetă de forma `v?<cifră>…`; altceva (de pildă `engine-v2`) nu este o versiune.
fn parse(tag: &str) -> Option<Version> {
    let s = tag.strip_prefix('v').unwrap_or(tag);
    let s = s.split('+').next()?;
    let (core, pre) = match s.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (s, None),
    };
    let number = |p: &str| {
        (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            .then(|| p.parse::<u64>().ok())
            .flatten()
    };
    let mut core = core.split('.').map(number).collect::<Option<Vec<_>>>()?;
    while core.last() == Some(&0) {
        core.pop();
    }
    let pre = match pre {
        None => Vec::new(),
        Some(pre) => pre
            .split('.')
            .map(|p| match number(p) {
                Some(n) => Some(Ident::Num(n)),
                None => (!p.is_empty()).then(|| Ident::Text(p.to_string())),
            })
            .collect::<Option<Vec<_>>>()?,
    };
    Some(Version { core, pre })
}

/// Cea mai nouă etichetă din răspunsul GitHub (`tag_name` la lansări, `name` la etichete), fără
/// ciorne; pre-lansările se numără.
fn newest_in(json: &str, key: &str) -> Result<Option<(Version, String)>, String> {
    let list: Vec<Value> =
        serde_json::from_str(json).map_err(|e| format!("Răspuns neașteptat de la GitHub: {e}"))?;
    Ok(list
        .iter()
        .filter(|item| item["draft"] != true)
        .filter_map(|item| item[key].as_str())
        .filter_map(|tag| Some((parse(tag)?, tag.to_string())))
        .max_by(|a, b| a.0.cmp(&b.0)))
}

/// Cea mai nouă versiune publicată: din lansări, iar dacă nu există niciuna, din etichete.
fn newest(
    fetch: impl Fn(&str) -> Result<String, String>,
) -> Result<Option<(Version, String)>, String> {
    let releases = fetch(&format!("{API}/releases?per_page=20"))?;
    if let Some(found) = newest_in(&releases, "tag_name")? {
        return Ok(Some(found));
    }
    newest_in(&fetch(&format!("{API}/tags?per_page=30"))?, "name")
}

/// Ce îi spunem utilizatorului.
fn verdict(current: &str, newest: Option<(Version, String)>) -> String {
    match newest {
        None => {
            format!("Nu există încă nicio versiune publicată (ai {current}). Versiuni: {RELEASES}")
        }
        Some((v, tag)) if parse(current).is_some_and(|mine| v > mine) => format!(
            "Există versiunea {}: {RELEASES} (ai {current}).",
            tag.trim_start_matches('v')
        ),
        Some(_) => format!("Ai cea mai nouă versiune ({current})."),
    }
}

/// O cerere GET cu `curl`; întoarce corpul răspunsului 200.
fn curl(url: &str) -> Result<String, String> {
    let out = Command::new("curl")
        .args(["-sSL", "--proto", "=https", "--proto-redir", "=https"])
        .args(["--connect-timeout", "10", "--max-time", "20"])
        .args(["-H", "Accept: application/vnd.github+json"])
        .args(["-A", "TURNIR-check-update", "-w", "\n%{http_code}", url])
        .output()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "Nu găsesc programul „curl”".to_string(),
            _ => format!("Nu pot porni „curl”: {e}"),
        })?;
    if !out.status.success() {
        return Err(format!(
            "Nu pot ajunge la api.github.com (fără internet?): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    match text.rsplit_once('\n') {
        Some((body, "200")) => Ok(body.to_string()),
        Some((_, "403" | "429")) => Err(
            "GitHub limitează întrebările fără cont (60 pe oră de la o adresă); încearcă mai târziu"
                .into(),
        ),
        Some((_, code)) => Err(format!("GitHub a răspuns cu codul {code}")),
        None => Err("Răspuns neașteptat de la „curl”".into()),
    }
}

/// `turnir check-update`.
pub(crate) fn run() -> Result<(), String> {
    println!("Întreb api.github.com dacă există o versiune mai nouă; GitHub vede adresa ta IP.");
    let found = newest(curl).map_err(|e| format!("{e}. Versiunile sunt la {RELEASES}"))?;
    println!("{}", verdict(env!("CARGO_PKG_VERSION"), found));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(tag: &str) -> Version {
        parse(tag).unwrap_or_else(|| panic!("{tag} is a version"))
    }

    #[test]
    fn versions_compare_as_in_semver() {
        let ascending = [
            "v0.9.0",
            "0.10.0-alpha",
            "v0.10.0-alpha.1",
            "v0.10.0-alpha.9",
            "v0.10.0-alpha.10",
            "v0.10.0-alpha.beta",
            "v0.10.0-beta.2",
            "v0.10.0-rc.1",
            "v0.10.0",
            "v0.10.1-alpha.1",
            "v0.11.0",
            "1.0.0",
        ];
        for pair in ascending.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
        assert_eq!(v("v1.2"), v("1.2.0"));
        assert_eq!(v("v1.2.0+build.7"), v("1.2.0"));
    }

    #[test]
    fn only_version_tags_count() {
        for tag in [
            "engine-v1.0.0",
            "nightly",
            "v",
            "",
            "v1..2",
            "v1.x",
            "v1.0.0-",
            "V2",
        ] {
            assert!(parse(tag).is_none(), "{tag:?}");
        }
    }

    #[test]
    fn the_newest_release_skips_drafts_and_other_tags_and_keeps_prereleases() {
        let json = r#"[
            {"tag_name": "v0.20.0-alpha.1", "draft": true, "prerelease": true},
            {"tag_name": "engine-v9.0.0", "draft": false, "prerelease": false},
            {"tag_name": "v0.11.10-alpha.1", "draft": false, "prerelease": true},
            {"tag_name": "v0.11.9", "draft": false, "prerelease": false}
        ]"#;
        let (_, tag) = newest_in(json, "tag_name").unwrap().unwrap();
        assert_eq!(tag, "v0.11.10-alpha.1");
    }

    #[test]
    fn without_releases_the_tags_are_used() {
        let fetch = |url: &str| -> Result<String, String> {
            Ok(if url.contains("/releases?") {
                r#"[{"tag_name": "v9.0.0", "draft": true}]"#.to_string()
            } else {
                r#"[{"name": "v0.3.0"}, {"name": "v0.4.0-alpha.2"}]"#.to_string()
            })
        };
        assert_eq!(newest(fetch).unwrap().unwrap().1, "v0.4.0-alpha.2");
        assert!(newest(|_| Ok("[]".into())).unwrap().is_none());
    }

    #[test]
    fn bad_answers_are_errors() {
        assert!(newest(|_| Ok(r#"{"message": "Not Found"}"#.into())).is_err());
        assert!(newest(|_| Ok("<html>".into())).is_err());
        assert_eq!(
            newest(|_| Err("fără internet".into())).unwrap_err(),
            "fără internet"
        );
    }

    #[test]
    fn the_verdict_names_the_newer_version() {
        let found = |tag: &str| Some((v(tag), tag.to_string()));
        let newer = verdict("0.11.3", found("v0.11.4-alpha.1"));
        assert!(
            newer.starts_with("Există versiunea 0.11.4-alpha.1: https://"),
            "{newer}"
        );
        // Pre-lansarea aceleiași versiuni nu este mai nouă decât programul.
        for same in ["v0.11.3-alpha.1", "v0.11.3", "v0.10.0"] {
            assert_eq!(
                verdict("0.11.3", found(same)),
                "Ai cea mai nouă versiune (0.11.3)."
            );
        }
        assert!(verdict("0.11.3", None).starts_with("Nu există încă nicio versiune publicată"));
        // Versiunea programului trebuie să poată fi citită.
        assert!(parse(env!("CARGO_PKG_VERSION")).is_some());
    }
}
