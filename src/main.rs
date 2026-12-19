use vre_consciousness_benchmark::{run, Study};
use std::{env, fs, process};

fn main() {
    if let Err(error) = execute() { eprintln!("{error}"); process::exit(1); }
}

fn execute() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 || args[1] != "study" {
        return Err("usage: vre-consciousness-benchmark study <study.json> <result.json>".into());
    }
    let study: Study = serde_json::from_str(&fs::read_to_string(&args[2]).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let result = run(&study)?;
    let json = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
    fs::write(&args[3], format!("{json}\n")).map_err(|e| e.to_string())?;
    println!("{}", args[3]);
    Ok(())
}
