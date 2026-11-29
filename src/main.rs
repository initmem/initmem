mod project;
use std::{
    env, fs,
    io::{self, Write},
};
const HELP: &str = "Usage: initmem [directory] [--type type] [--goal goal]";
fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}
fn run() -> io::Result<&'static str> {
    let mut args = env::args_os().skip(1);
    let (mut root, mut kind, mut goal) = (None, String::new(), String::new());
    let mut positional = false;
    while let Some(arg) = args.next() {
        if !positional {
            let text = arg.to_str().unwrap_or("");
            if text == "--" {
                positional = true;
                continue;
            }
            if text == "-h" || text == "--help" {
                return Ok(HELP);
            }
            let (name, value) = text
                .split_once('=')
                .map_or((text, None), |(n, v)| (n, Some(v)));
            if name == "--type" || name == "--goal" {
                let value = match value {
                    Some(v) => v.to_owned(),
                    None => args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .filter(|v| !v.starts_with("--"))
                        .ok_or_else(|| invalid(HELP))?,
                };
                if name == "--type" {
                    kind = value
                } else {
                    goal = value
                }
                continue;
            }
            if text.starts_with('-') {
                return Err(invalid(HELP));
            }
        }
        if root.replace(arg).is_some() {
            return Err(invalid(HELP));
        }
    }
    let root = fs::canonicalize(root.unwrap_or_else(|| ".".into()))?;
    if !root.is_dir() {
        return Err(invalid("Choose an existing directory"));
    }
    let plan = project::inspect(&root, &kind, &goal)?;
    if plan.is_empty() {
        return Ok("Memory files are up to date.");
    }
    println!("{}:", root.display());
    for change in &plan {
        println!("  {}", change.label());
    }
    loop {
        print!("Apply these changes? [y/N] ");
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        match answer.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => {
                project::apply(&root, &plan, &kind, &goal)?;
                return Ok("Changes applied.");
            }
            "" | "n" | "no" => return Ok("Cancelled."),
            _ => println!("Enter y or n."),
        }
    }
}
fn main() {
    match run() {
        Ok(message) => println!("{message}"),
        Err(e) => {
            eprintln!("initmem: {e}");
            std::process::exit(1)
        }
    }
}
