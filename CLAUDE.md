# <Projekt>

<Ein bis drei Sätze: was das Programm tut und für wen. Begriffe aus `CONTEXT.md`.> Sei knapp.

## Standards

Dieses Repo folgt dem Plugin `rust-standards` (eingebunden über `.claude/settings.json`). Lies die
passende Skill, bevor du handelst:

- `rust-architektur`: Kern mit Ports und Adaptern, wohin neuer Code gehört.
- `rust-typen`: Aufbau jedes Rust-Typs, Kommentare, Lints.
- `specs`: Verhalten als Szenario, Spec → Test → Code.
- `adr`: Entscheidungen festhalten und zitieren.
- `fachsprache`: Wörter aus `CONTEXT.md`, nie die unter _Avoid_.
- Beim Schreiben, Prüfen und Portieren von Rust zusätzlich `rust-best-practices`, `rust-review`,
  `rust-port`. Bei Widerspruch gelten `rust-architektur` und `rust-typen`.

Was dieses Repo abweichend oder zusätzlich entscheidet, steht in `docs/adr/` und gilt vor dem
Plugin.

## Quellen der Wahrheit

- Verhalten: `docs/specs/`, je Szenario eine ID. Format: `docs/specs/README.md`.
- Begriffe: `CONTEXT.md`.
- Entscheidungen: `docs/adr/`. Lies sie vor jeder Änderung an Architektur, Technikwahl oder Ablauf.
- Tickets und offene Entscheidungen: GitHub-Issues, Entscheidungen im Issue unter „Entscheidungen“.

## Architektur

Ein Cargo-Workspace, Abhängigkeiten zeigen nur nach innen (ADR-0001):

- `crates/kern`: Domäne, Anwendungsfall `Programm`, Ports. **Keine Dependencies**, keine
  Primitiven, keine Formate von draußen. Ordner je Fachteil, entlang der Specs.
- `crates/io`: jeder Zugriff nach draußen außer der Oberfläche, je Technik ein Modul.
- `src/main.rs`: nur Klebstoff.

`tests/architektur.rs` prüft die Manifeste.

## Regeln

- Jedes Verhalten steht zuerst als Szenario in `docs/specs/`, dann kommt der Test, dann der Code.
  Testnamen beginnen mit der ID (`fn aus_04_…`), Tests für Voraussetzungen mit `basis_`.
- Kommentare auf Deutsch: `//!` je Datei, `///` an jedem öffentlichen Teil, `// ADR-NNNN: <Satz>`
  für ein Warum, `// SAFETY:` an jedem `unsafe`-Block.
- Texte einer Oberfläche nie im Code: Der Kern nennt eine `Text`-Variante, der Wortlaut steht in der
  Sprachdatei des Adapters.
- Befehle über `make` (`make help`). Vor jedem Commit `make check`; der Pre-commit-Hook
  (`.githooks/`, einschalten mit `make hooks`) prüft Format und Clippy.
- WSL hat 7 GB: nie zwei Builds gleichzeitig, `jobs = 2` bleibt (`.cargo/config.toml`).
- Arbeit auf einem Feature-Branch mit Pull Request; `main` nur über PRs. Den Merge macht der Mensch.
- Offene Fragen vor größeren Änderungen zuerst stellen, je mit Vorschlag, eine nach der anderen.
