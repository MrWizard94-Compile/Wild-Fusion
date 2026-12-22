use std::env;
use std::path::Path;
use wf_persistence_core::{
    create_backup, expected_prefix_sha, hash_dir_files, migrate_staged, recover_layout,
    restore_backup, run_crash_step, run_rc_r007_step, StorageLayout,
};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: persistence_cli <subcommand> ...");
        std::process::exit(2);
    }
    match args[1].as_str() {
        "crash-step" => {
            let layout = StorageLayout::parse(&args[2]).unwrap_or_else(|e| {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(2);
            });
            let dir = Path::new(&args[3]);
            let point = &args[4];
            let block = args.get(5).map(|s| s == "--block").unwrap_or(false);
            if let Err(e) = run_crash_step(layout, dir, point, block) {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(3);
            }
        }
        "rc-r007-step" => {
            let dir = Path::new(&args[2]);
            let boundary = &args[3];
            let block = args.get(4).map(|s| s == "--block").unwrap_or(false);
            if let Err(e) = run_rc_r007_step(dir, boundary, block) {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(3);
            }
        }
        "recover" => {
            let layout = StorageLayout::parse(&args[2]).unwrap_or_else(|e| {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(2);
            });
            let dir = Path::new(&args[3]);
            match recover_layout(layout, dir) {
                Ok((_, rep)) => println!("{}", serde_json::to_string(&rep).unwrap()),
                Err(e) => {
                    println!("{}", serde_json::to_string(&e).unwrap());
                    std::process::exit(3);
                }
            }
        }
        "prefix-sha" => {
            let count: usize = args[2].parse().unwrap_or(0);
            println!("{{\"count\":{},\"sha256\":\"{}\"}}", count, expected_prefix_sha(count));
        }
        "backup" => {
            let layout = StorageLayout::parse(&args[2]).unwrap();
            match create_backup(Path::new(&args[3]), Path::new(&args[4]), layout, "backup:cli") {
                Ok(m) => println!("{}", serde_json::to_string(&m).unwrap()),
                Err(e) => {
                    println!("{}", serde_json::to_string(&e).unwrap());
                    std::process::exit(3);
                }
            }
        }
        "restore" => match restore_backup(Path::new(&args[2]), Path::new(&args[3])) {
            Ok(m) => println!("{}", serde_json::to_string(&m).unwrap()),
            Err(e) => {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(3);
            }
        },
        "migrate" => {
            let layout = StorageLayout::parse(&args[2]).unwrap();
            let inject_fail = args.get(6).map(|s| s == "--inject-fail").unwrap_or(false);
            match migrate_staged(Path::new(&args[3]), Path::new(&args[4]), layout, &args[5], inject_fail) {
                Ok(r) => println!("{}", serde_json::to_string(&r).unwrap()),
                Err(e) => {
                    println!("{}", serde_json::to_string(&e).unwrap());
                    std::process::exit(3);
                }
            }
        }
        "hash-dir" => match hash_dir_files(Path::new(&args[2])) {
            Ok(m) => println!("{}", serde_json::to_string(&m).unwrap()),
            Err(e) => {
                println!("{}", serde_json::to_string(&e).unwrap());
                std::process::exit(3);
            }
        },
        other => {
            eprintln!("{{\"error\":\"UNKNOWN_SUBCOMMAND\",\"subcommand\":\"{}\"}}", other);
            std::process::exit(2);
        }
    }
}
