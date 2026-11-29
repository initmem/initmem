mod project;
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, Write},
};
const HELP: &str =
    "Usage: initmem [directory] [--type type] [--goal goal] [-y|--yes] [-V|--version]";
fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}

#[derive(Debug, PartialEq)]
enum Command {
    Print(String),
    Init {
        root: Option<OsString>,
        kind: String,
        goal: String,
        yes: bool,
    },
}

fn parse_args<I: IntoIterator<Item = OsString>>(args: I) -> io::Result<Command> {
    let mut args = args.into_iter();
    let (mut root, mut kind, mut goal) = (None, String::new(), String::new());
    let mut positional = false;
    let mut yes = false;
    while let Some(arg) = args.next() {
        if !positional {
            let Some(text) = arg.to_str() else {
                if arg.as_encoded_bytes().starts_with(b"-") {
                    return Err(invalid(HELP));
                }
                if root.replace(arg).is_some() {
                    return Err(invalid(HELP));
                }
                continue;
            };
            if text == "--" {
                positional = true;
                continue;
            }
            if text == "-h" || text == "--help" {
                return Ok(Command::Print(HELP.to_owned()));
            }
            if text == "-V" || text == "--version" {
                return Ok(Command::Print(format!(
                    "initmem {}",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            if text == "-y" || text == "--yes" {
                yes = true;
                continue;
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
                if value.trim().is_empty() {
                    return Err(invalid(HELP));
                }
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
    Ok(Command::Init {
        root,
        kind,
        goal,
        yes,
    })
}

fn run() -> io::Result<String> {
    let (root, kind, goal, yes) = match parse_args(env::args_os().skip(1))? {
        Command::Print(message) => return Ok(message),
        Command::Init {
            root,
            kind,
            goal,
            yes,
        } => (root, kind, goal, yes),
    };
    let root = fs::canonicalize(root.unwrap_or_else(|| ".".into()))?;
    if !root.is_dir() {
        return Err(invalid("Choose an existing directory"));
    }
    let plan = project::inspect(&root, &kind, &goal)?;
    if plan.is_empty() {
        return Ok("Memory files are up to date.".to_owned());
    }
    println!("{}:", root.display());
    for change in &plan {
        println!("  {}", change.label());
    }
    if yes {
        project::apply(&root, &plan, &kind, &goal)?;
        return Ok("Changes applied.".to_owned());
    }
    loop {
        print!("Apply these changes? [y/N] ");
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        match answer.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => {
                project::apply(&root, &plan, &kind, &goal)?;
                return Ok("Changes applied.".to_owned());
            }
            "" | "n" | "no" => return Ok("Cancelled.".to_owned()),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn os(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn parses_help_and_version() {
        assert_eq!(
            parse_args(os(&["-h"])).unwrap(),
            Command::Print(HELP.to_owned())
        );
        assert_eq!(
            parse_args(os(&["--help"])).unwrap(),
            Command::Print(HELP.to_owned())
        );
        assert_eq!(
            parse_args(os(&["-V"])).unwrap(),
            Command::Print(format!("initmem {}", env!("CARGO_PKG_VERSION")))
        );
        assert_eq!(
            parse_args(os(&["--version"])).unwrap(),
            Command::Print(format!("initmem {}", env!("CARGO_PKG_VERSION")))
        );
    }

    #[test]
    fn parses_init_flags_and_positional_dash_path() {
        assert_eq!(
            parse_args(os(&[])).unwrap(),
            Command::Init {
                root: None,
                kind: String::new(),
                goal: String::new(),
                yes: false,
            }
        );

        assert_eq!(
            parse_args(os(&[
                "workspace",
                "--type",
                "CLI",
                "--goal=Track decisions",
                "--yes"
            ]))
            .unwrap(),
            Command::Init {
                root: Some(OsString::from("workspace")),
                kind: "CLI".to_owned(),
                goal: "Track decisions".to_owned(),
                yes: true,
            }
        );

        assert_eq!(
            parse_args(os(&["-y", "--", "-weird-dir"])).unwrap(),
            Command::Init {
                root: Some(OsString::from("-weird-dir")),
                kind: String::new(),
                goal: String::new(),
                yes: true,
            }
        );
    }

    #[test]
    fn rejects_invalid_flags_and_duplicate_directory() {
        for bad in [
            vec!["--unknown"],
            vec!["--type="],
            vec!["--goal=   "],
            vec!["--type"],
            vec!["--type", "--yes"],
            vec!["dir1", "dir2"],
        ] {
            let err = parse_args(os(&bad)).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "for {bad:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn handles_non_utf8_arguments_safely() {
        use std::os::unix::ffi::OsStringExt;

        let bad_flag = OsString::from_vec(vec![b'-', 0xff]);
        assert!(parse_args([bad_flag]).is_err());

        let non_utf8_dir = OsString::from_vec(vec![b'd', b'i', b'r', 0xff]);
        assert_eq!(
            parse_args([non_utf8_dir.clone()]).unwrap(),
            Command::Init {
                root: Some(non_utf8_dir),
                kind: String::new(),
                goal: String::new(),
                yes: false,
            }
        );
    }
}
