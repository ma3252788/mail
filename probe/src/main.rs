//! Shows that Slint can display an image that is drawn on demand at exactly
//! the device pixels it takes, and what Apple's symbols cost that way.
//!
//!     probe mechanism                      known pixels through Slint, on any system
//!     probe cold TABLE UPLOAD TIMES        the first lookup and drawing, in fresh processes, on a Mac
//!     probe symbols TABLE PRIVATE UPLOAD   every role's symbol, on a Mac

mod blend;
#[cfg(target_os = "macos")]
mod cold;
mod mechanism;
mod stage;
#[cfg(target_os = "macos")]
mod symbols;
mod system_symbols;

#[cfg(target_os = "macos")]
use std::path::Path;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let failures = match arguments.as_slice() {
        ["mechanism"] => {
            stage::install();
            mechanism::run()
        }
        #[cfg(target_os = "macos")]
        ["cold", table, upload, times] => {
            cold::runs(Path::new(table), Path::new(upload), times.parse().expect("a number of processes"))
        }
        // One of the processes that `cold` starts. It does nothing before it asks for a symbol.
        #[cfg(target_os = "macos")]
        ["cold-once", table, variant] => cold::once(Path::new(table), variant),
        #[cfg(target_os = "macos")]
        ["symbols", table, private, upload] => {
            stage::install();
            symbols::run(Path::new(table), Path::new(private), Path::new(upload))
        }
        _ => {
            eprintln!("probe mechanism | probe cold TABLE UPLOAD TIMES | probe symbols TABLE PRIVATE UPLOAD");
            // Other systems have no symbols to ask for.
            println!("this system has the symbol `envelope`: {}", system_symbols::exists("envelope"));
            2
        }
    };
    if failures != 0 {
        std::process::exit(1);
    }
}
