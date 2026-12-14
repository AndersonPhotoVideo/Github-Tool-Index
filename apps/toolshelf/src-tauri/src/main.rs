#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(index) = args.iter().position(|arg| arg == "--router") {
        args.remove(index);
        if let Err(err) = toolshelf_router::run_blocking(&args) {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return;
    }
    toolshelf_lib::run();
}
