//! Nur Klebstoff: baut die Adapter, ruft den Anwendungsfall, macht aus `Ende` den Exit-Code.

use std::process::ExitCode;

use kern::{Ende, Programm};

fn main() -> ExitCode {
    match Programm::new().starten() {
        Ende::Fertig => ExitCode::SUCCESS,
    }
}
