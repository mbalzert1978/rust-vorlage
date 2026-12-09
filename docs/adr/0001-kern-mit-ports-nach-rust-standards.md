# ADR-0001: Ein Kern ohne Abhängigkeiten, der nur über Ports steuert

Status: gilt.

## Kontext

Regeln, Oberfläche und Zugriffe nach draußen wachsen sonst ineinander. Der Grundsatz gilt für alle
Rust-Repos und steht im Plugin `rust-standards` (Skill `rust-architektur`).

## Warum der Code es nicht selbst sagt

Dass die Crates so geschnitten sind, sieht man; *warum* der Kern keine einzige Abhängigkeit haben
darf und Adapter sich nicht kennen dürfen, sieht man nicht. Wer eine Kleinigkeit braucht, trägt sonst
schnell eine Crate in `crates/kern/Cargo.toml` ein.

## Entscheidung

Dieses Repo folgt der Skill `rust-architektur` ohne Abweichung: Cargo-Workspace mit `crates/kern`
(keine Dependencies, Ports, nach Fachteilen geschnitten), `crates/io` (je Technik ein Modul) und dem
Binary als Klebstoff. Eine weitere Adapter-Crate gibt es nur für eine neue Art von Grenze.

Abweichungen von der Skill bekommen eine eigene ADR, die diese ergänzt.

## Folgen

- Jede Spec-Regel lässt sich ohne Außenwelt mit Attrappen der Ports testen
  (`crates/kern/tests/attrappen/`).
- Neuer Zugriff nach draußen: zuerst ein Port im Fachteil des Kerns, dann ein Modul in `crates/io`.
- `tests/architektur.rs` hält die Manifeste fest.

## Betroffene Symbole

- `crates/kern/Cargo.toml`, `crates/io/Cargo.toml`, `Cargo.toml`
- `kern::Programm`, `src/main.rs`, `tests/architektur.rs`
