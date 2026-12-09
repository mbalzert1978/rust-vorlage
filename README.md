# rust-vorlage

Vorlage für neue Rust-Repos: Cargo-Workspace mit Kern, Ports und Adaptern, Lints, Make, Pre-commit-Hook,
CI und den Dokumenten, die jedes Repo selbst führt. Die Standards selbst (Architektur, Rust-Typen,
Specs, ADRs, Skills) liegen zentral im Plugin
[`rust-standards`](https://github.com/mbalzert1978/rust-standards) und werden nicht kopiert.

## Neues Repo anlegen

```sh
gh repo create <name> --template mbalzert1978/rust-vorlage --private --clone
cd <name>
make hooks
```

Oder auf GitHub: **Use this template**.

Danach:

1. `rust-vorlage` im Wurzel-`Cargo.toml` durch den Namen ersetzen.
2. `<Projekt>` und die Platzhalter in `CLAUDE.md` und `CONTEXT.md` füllen.
3. Diese README ersetzen.
4. Claude Code im Repo öffnen und die Installation des Plugins `rust-standards` bestätigen.
5. `make check`.

## Was drin ist

| Pfad | Wofür |
|---|---|
| `crates/kern` | Domäne, Anwendungsfälle, Ports, ohne Dependencies |
| `crates/io` | Adapter nach draußen, je Technik ein Modul |
| `src/main.rs` | Klebstoff |
| `tests/architektur.rs` | prüft, dass Abhängigkeiten nur nach innen zeigen |
| `Cargo.toml` | Workspace, zentrale Lints |
| `CLAUDE.md` | Anweisungen für Claude, verweist auf die Skills |
| `CONTEXT.md` | Fachsprache des Repos |
| `docs/adr/` | Vorlage und ADR-0001 (folgt `rust-standards`) |
| `docs/specs/` | Specs des Repos |
| `.claude/settings.json` | bindet das Plugin `rust-standards` ein |
| `.githooks/`, `Makefile`, `.github/workflows/ci.yml` | Prüfungen lokal und in CI |

## Updates

Standards und Skills kommen aktuell aus dem Plugin (`/plugin marketplace update rust-standards`).
Ändert sich diese Vorlage, übernimmst du das in bestehende Repos von Hand; sie ändert sich selten.
