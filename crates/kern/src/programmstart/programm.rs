//! Der Anwendungsfall: hält die Ports und führt die Abläufe aus.

use super::Ende;

/// Hält die Ports, gebündelt nach dem, was zusammengehört, und bietet die Anwendungsfälle an.
///
/// Ein neuer Port wird Typparameter seines Bündels, ein neuer Anwendungsfall eine Methode.
#[derive(Debug)]
pub struct Programm {}

impl Programm {
    /// Baut das Programm aus seinen Ports.
    pub fn new() -> Self {
        Programm {}
    }

    /// Führt einen Lauf aus und sagt, wie er endet.
    pub fn starten(&self) -> Ende {
        Ende::Fertig
    }
}

impl Default for Programm {
    fn default() -> Self {
        Programm::new()
    }
}
