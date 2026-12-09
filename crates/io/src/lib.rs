//! Adapter für jeden Zugriff nach draußen außer der Oberfläche (ADR-0001).
//!
//! Je Technik ein Modul (`mod sqlite;`, `mod http;`), benannt nach der Technik. Die Module kennen
//! sich nicht; diese Datei deklariert sie nur.
