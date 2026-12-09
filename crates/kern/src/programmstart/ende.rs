//! Wie ein Lauf des Programms endet.

/// Wie ein Lauf des Programms endet; das Binary macht daraus den Exit-Code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ende {
    /// Der Lauf ist ohne Fehler zu Ende.
    Fertig,
}
