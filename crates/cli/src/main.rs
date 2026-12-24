#![forbid(unsafe_code)]

fn main() {
    if let Err(err) = parabok_cli::run() {
        eprintln!("{}", parabok_cli::error_body(&err));
        std::process::exit(1);
    }
}
