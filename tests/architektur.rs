//! Die Abhängigkeiten zeigen nach innen (ADR-0001): Der Kern hängt von nichts ab, die Adapter nur
//! vom Kern, und nur das Binary kennt alle.
//!
//! Was eine Crate nicht in ihrem `Cargo.toml` hat, kann sie nicht importieren; der Compiler
//! erzwingt den Rest. Dieser Test hält die Manifeste fest.

use std::{fs, path::Path};

/// Die Adapter-Crates: Sie setzen Ports des Kerns um. `io` nimmt jeden Zugriff nach draußen außer
/// der Oberfläche auf, je Technik ein Modul. Eine neue Adapter-Crate (nur für eine neue Art von
/// Grenze, etwa `oberflaeche`) kommt hier hinzu.
const ADAPTER: &[&str] = &["io"];

/// Eine Abhängigkeit aus einem `Cargo.toml`: ihr Name und, falls lokal, ihr Pfad.
#[derive(Debug, PartialEq, Eq)]
struct Abhaengigkeit {
    name: String,
    pfad: Option<String>,
}

/// Die Abhängigkeiten eines Manifests aus allen `*dependencies`-Abschnitten, auch
/// `[target.'cfg(..)'.dependencies]` und `[dev-dependencies]`.
fn abhaengigkeiten(manifest: &str) -> Vec<Abhaengigkeit> {
    let mut in_abhaengigkeiten = false;
    let mut ergebnis = Vec::new();
    for zeile in manifest.lines().map(str::trim) {
        if zeile.starts_with('[') {
            in_abhaengigkeiten = zeile.trim_end_matches(']').ends_with("dependencies");
            continue;
        }
        if !in_abhaengigkeiten || zeile.is_empty() || zeile.starts_with('#') {
            continue;
        }
        let Some((name, wert)) = zeile.split_once('=') else {
            continue;
        };
        let name = name.trim();
        // Fortsetzungszeilen mehrzeiliger Werte (etwa `"Win32_Foundation",`) haben kein `=`
        // vor einem Namen ohne Anführungszeichen.
        if name.is_empty() || name.contains('"') {
            continue;
        }
        let pfad = wert
            .split_once("path = \"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(pfad, _)| pfad.to_owned());
        ergebnis.push(Abhaengigkeit {
            name: name.to_owned(),
            pfad,
        });
    }
    ergebnis
}

fn manifest_von(crate_name: &str) -> String {
    let pfad = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("crates")
        .join(crate_name)
        .join("Cargo.toml");
    fs::read_to_string(&pfad).unwrap_or_else(|fehler| panic!("{}: {fehler}", pfad.display()))
}

#[test]
fn basis_der_kern_hat_keine_abhaengigkeiten() {
    let abhaengig = abhaengigkeiten(&manifest_von("kern"));
    assert_eq!(
        abhaengig,
        [],
        "crates/kern/Cargo.toml muss ohne Abhängigkeiten bleiben"
    );
}

#[test]
fn basis_adapter_haengen_nur_am_kern_und_nicht_aneinander() {
    for adapter in ADAPTER {
        let lokal: Vec<_> = abhaengigkeiten(&manifest_von(adapter))
            .into_iter()
            .filter_map(|abhaengigkeit| abhaengigkeit.pfad)
            .collect();
        assert_eq!(
            lokal,
            ["../kern"],
            "crates/{adapter} darf von den eigenen Crates nur den Kern kennen"
        );
    }
}

#[test]
fn basis_das_binary_verdrahtet_kern_und_alle_adapter() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("Cargo.toml lesbar");
    let mut lokal: Vec<_> = abhaengigkeiten(&manifest)
        .into_iter()
        .filter(|abhaengigkeit| abhaengigkeit.pfad.is_some())
        .map(|abhaengigkeit| abhaengigkeit.name)
        .collect();
    lokal.sort();
    let mut erwartet: Vec<_> = ["kern"]
        .iter()
        .chain(ADAPTER)
        .map(ToString::to_string)
        .collect();
    erwartet.sort();
    assert_eq!(
        lokal, erwartet,
        "das Binary kennt den Kern und jeden Adapter"
    );
}

#[test]
fn basis_die_pruefung_liest_alle_abhaengigkeitsabschnitte() {
    let manifest = r#"
[package]
name = "x"

[dependencies]
kern = { path = "../kern" }

[target.'cfg(windows)'.dependencies]
windows-sys = { workspace = true, features = [
    "Win32_Foundation",
] }

[dev-dependencies]
anders = "1"

[lints]
workspace = true
"#;
    let namen: Vec<_> = abhaengigkeiten(manifest)
        .into_iter()
        .map(|abhaengigkeit| abhaengigkeit.name)
        .collect();
    assert_eq!(namen, ["kern", "windows-sys", "anders"], "aus {manifest}");
}
