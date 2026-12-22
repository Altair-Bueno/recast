use clap::CommandFactory;
use clap_complete::generate_to;
use clap_complete::Shell;

use std::error::Error;

include!("src/cli.rs");

const COMPLETIONS_DIR: &str = "target/completions";

fn gen_completions() -> Result<(), Box<dyn Error>> {
    _ = std::fs::create_dir(COMPLETIONS_DIR);
    let mut cmd = Config::command();
    for shell in Shell::value_variants() {
        let path = generate_to(*shell, &mut cmd, "recast", COMPLETIONS_DIR)?;
        println!("cargo:warning=RECAST_{shell}={path:?}");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=src/cli.rs");

    let res = gen_completions();
    println!("cargo::warning=RECAST_GENCOMPL={res:?}");

    Ok(())
}
