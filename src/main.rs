mod codegen;
mod model;
mod validate;

use std::env;
use std::fs;
use std::process;

use codegen::generate_rust;
use model::InterfaceSpec;
use validate::validate_spec;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        print_usage_and_exit();
    }

    let command = args[1].as_str();
    let input_path = &args[2];

    let raw = match fs::read_to_string(input_path) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!("Failed to read '{}': {}", input_path, err);
            process::exit(1);
        }
    };

    let spec: InterfaceSpec = match serde_json::from_str(&raw) {
        Ok(spec) => spec,
        Err(err) => {
            eprintln!("Failed to parse JSON in '{}': {}", input_path, err);
            process::exit(1);
        }
    };

    match validate_spec(&spec) {
        Ok(()) => {}
        Err(errors) => {
            eprintln!("Validation failed:");
            for error in errors {
                eprintln!("  - {}", error);
            }
            process::exit(1);
        }
    }

    match command {
        "validate" => {
            println!(
                "Valid interface spec: {} controllers, {} signals",
                spec.controllers.len(),
                spec.signals.len()
            );
        }
        "generate-rust" => {
            if args.len() < 4 {
                eprintln!("Missing output path for generate-rust");
                process::exit(1);
            }

            let output_path = &args[3];
            let generated = generate_rust(&spec);
            if let Err(err) = fs::write(output_path, generated) {
                eprintln!("Failed to write '{}': {}", output_path, err);
                process::exit(1);
            }

            println!("Generated Rust definitions at '{}'", output_path);
        }
        _ => {
            eprintln!("Unknown command '{}'", command);
            print_usage_and_exit();
        }
    }
}

fn print_usage_and_exit() -> ! {
    eprintln!("Usage:");
    eprintln!("  interface-forge validate <spec.json>");
    eprintln!("  interface-forge generate-rust <spec.json> <output.rs>");
    process::exit(1);
}
