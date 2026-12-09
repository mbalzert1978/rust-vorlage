//! Attrappen der Ports für die Tests des Kerns: Sie setzen je einen Port um und merken sich die
//! Aufrufe (`RefCell<Vec<_>>`), damit ein Test sie nach dem Lauf befragen kann.
