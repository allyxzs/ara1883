use ara1883::grafico::grafico_svg;
use ara1883::nucleo::{analyze_text, demo_text};
use ara1883::web::serve;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut skip = false;
    for arg in raw {
        if skip {
            skip = false;
        } else if arg == "--lang" {
            skip = true;
        } else {
            args.push(arg);
        }
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => {
            println!("ara1883 1.0.0");
            ExitCode::SUCCESS
        }
        Some("demo") => {
            print!("{}", demo_text());
            ExitCode::SUCCESS
        }
        Some("surge") => match args.get(1) {
            Some(path) => match std::fs::read_to_string(path) {
                Ok(text) => match analyze_text(&text) {
                    Ok(res) => {
                        println!("{}", res.to_json());
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("usage: ara1883 surge <file.json>");
                ExitCode::from(2)
            }
        },
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, svg) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::FAILURE
                    }
                },
                None => {
                    print!("{svg}");
                    ExitCode::SUCCESS
                }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            println!("usage: ara1883 demo | surge <file.json> | grafico [path] | serve | --version [--lang en|pt|es]");
            ExitCode::from(2)
        }
    }
}
