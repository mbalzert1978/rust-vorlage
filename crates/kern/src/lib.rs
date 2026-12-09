//! Der Kern: Domäne, Anwendungsfälle und Ports, nach Fachteilen geschnitten (ADR-0001).
//!
//! Exportiert flach, was Adapter und Binary brauchen; den Schnitt in Fachteile sehen sie nicht.

mod programmstart;

pub use programmstart::{Ende, Programm};
