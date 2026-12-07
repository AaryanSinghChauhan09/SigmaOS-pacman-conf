use sigmaos_pacman_conf::{ConfigOption, PacmanConf, Repository, SigLevel};
use std::path::PathBuf;
use std::process;

fn config_path() -> PathBuf {
    PathBuf::from("/etc/pacman.conf")
}

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/pacman-conf.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/pacman-conf.json"))
}

fn parse_siglevel(s: &str) -> SigLevel {
    match s {
        "never" => SigLevel::Never,
        "optional" => SigLevel::Optional,
        "required" => SigLevel::Required,
        "package" => SigLevel::Package,
        "database" => SigLevel::Database,
        "database-optional" => SigLevel::DatabaseOptional,
        _ => SigLevel::Required,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add-repo, remove-repo, list-repos, add-option, remove-option, list-options, path");
        process::exit(1);
    }

    let mut conf = PacmanConf::new(config_path(), state_path())?;

    match args[1].as_str() {
        "add-repo" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-repo <name> <siglevel>", args[0]);
                process::exit(1);
            }
            let repo = Repository {
                name: args[2].clone(),
                sig_level: parse_siglevel(&args[3]),
                usage: "Install Upgrade".to_string(),
                servers: vec![],
                enabled: true,
            };
            conf.add_repository(repo);
            conf.save()?;
            println!("Repository added");
        }
        "remove-repo" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-repo <name>", args[0]);
                process::exit(1);
            }
            conf.remove_repository(&args[2])?;
            conf.save()?;
            println!("Repository removed");
        }
        "list-repos" => {
            for r in conf.repositories.values() {
                println!("{} - {:?} - enabled: {}", r.name, r.sig_level, r.enabled);
            }
        }
        "add-option" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add-option <key> <value> <section>", args[0]);
                process::exit(1);
            }
            conf.add_option(ConfigOption {
                key: args[2].clone(),
                value: args[3].clone(),
                section: args[4].clone(),
            });
            conf.save()?;
            println!("Option added");
        }
        "remove-option" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-option <key>", args[0]);
                process::exit(1);
            }
            conf.remove_option(&args[2]);
            conf.save()?;
            println!("Option removed");
        }
        "list-options" => {
            for o in &conf.options {
                println!("{} = {} [{}]", o.key, o.value, o.section);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
