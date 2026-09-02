use abidec_static::{decode, parse_types};
use std::env;
use std::process::ExitCode;

fn usage() -> &'static str {
    r#"Usage: abidec <types> <data>

Types: comma-separated static ABI types (uint256, int256, address, bool, bytes32)
Data:  hex string, with or without 0x prefix

Options:
  -h, --help     Print this help
  --version      Print version
"#
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }
    if args[0] == "--version" {
        println!("abidec {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        eprintln!("error: expected <types> and <data>");
        eprint!("{}", usage());
        return ExitCode::from(2);
    }
    let types = match parse_types(&args[0]) {
        Ok(types) => types,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    };
    let values = match decode(&types, &args[1]) {
        Ok(values) => values,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    };
    for (index, (spec, value)) in types.iter().zip(values.iter()).enumerate() {
        println!("[{index}] {} = {value}", spec.as_str());
    }
    ExitCode::SUCCESS
}
