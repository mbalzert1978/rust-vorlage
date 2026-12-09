# Specs

Fachliche Beispiele im Format **Angenommen / Wenn / Dann**, je Feature eine Datei. Regeln: Skill
`specs` aus `rust-standards`. Begriffe: `CONTEXT.md`.

```text
AUS-04 Ausleihe verlängert die Leihfrist          <- ID, Titel

Angenommen: das Mitglied "M-17" hat "Der Prozess" bis zum 3. März ausgeliehen
Wenn:       das Mitglied die Ausleihe verlängert
Dann:       läuft die Ausleihe bis zum 31. März
```

- ID stabil, nie neu vergeben. Testnamen beginnen mit der ID (`fn aus_04_…`), Voraussetzungen mit
  `basis_`.
- Gestrichenes und Zurückgestelltes bleibt am Ende der Datei stehen, mit Grund (und Datum).

## Specs

| Feature | Kürzel | Datei |
|---|---|---|
