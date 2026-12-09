//! Tests zum Programmstart. Je Szenario aus `docs/specs/` ein Test, dessen Name mit der ID beginnt.

mod attrappen;

use kern::{Ende, Programm};

#[test]
fn basis_ein_lauf_ohne_ports_endet_fertig() {
    assert_eq!(
        Programm::new().starten(),
        Ende::Fertig,
        "ohne Ports gibt es nichts, was scheitern kann"
    );
}
