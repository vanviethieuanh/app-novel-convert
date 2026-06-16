use std::env;
use std::fs;
use std::io::{self, Read};
use std::time::Instant;

mod greedy_translate;

fn main() {
    let args: Vec<String> = env::args().collect();

    match run(&args) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let t0 = Instant::now();
    eprintln!("loading dictionaries...");
    let translator = greedy_translate::Translator::load("dictionaries")?;
    eprintln!("loaded in {:?}", t0.elapsed());

    let input = if args.len() > 1 {
        fs::read_to_string(&args[1])?
    } else {
        eprintln!("reading from stdin...");
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        buf
    };

    let t1 = Instant::now();
    let output = translator.translate(&input);
    eprintln!("translated in {:?}", t1.elapsed());

    if args.len() > 2 {
        fs::write(&args[2], &output)?;
    } else {
        print!("{}", output);
    }

    Ok(())
}
