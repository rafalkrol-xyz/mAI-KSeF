//! `ksef` — CLI for issuing KSeF invoices from a template.
//!
//! Defaults to the KSeF TEST environment. Production requires `--env prod`.

use std::path::PathBuf;

use anyhow::Context;
use clap::{Parser, Subcommand, ValueEnum};
use ksef_core::{fa3, load_invoice, Client, Environment, Token};

#[derive(Parser)]
#[command(
    name = "ksef",
    about = "Issue KSeF invoices from a template. Defaults to the TEST environment.",
    version
)]
struct Cli {
    /// KSeF environment. Defaults to `test` so a real invoice is never issued by accident.
    #[arg(long, value_enum, default_value_t = EnvArg::Test, global = true)]
    env: EnvArg,

    #[command(subcommand)]
    command: Command,
}

#[derive(Copy, Clone, ValueEnum)]
enum EnvArg {
    Test,
    Prod,
}

impl From<EnvArg> for Environment {
    fn from(value: EnvArg) -> Self {
        match value {
            EnvArg::Test => Environment::Test,
            EnvArg::Prod => Environment::Production,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Verify the KSeF token authenticates against the selected environment.
    Auth,
    /// Render invoice.toml to FA(3) XML and validate locally, without sending.
    Build {
        /// Path to the invoice config (TOML).
        #[arg(short, long, default_value = "invoice.toml")]
        config: PathBuf,
        /// Optional path to write the XML to. Prints to stdout if omitted.
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Build and submit the invoice to KSeF, then report the submission reference.
    Issue {
        #[arg(short, long, default_value = "invoice.toml")]
        config: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let env: Environment = cli.env.into();

    match cli.command {
        Command::Auth => cmd_auth(env),
        Command::Build { config, out } => cmd_build(&config, out.as_deref()),
        Command::Issue { config } => cmd_issue(env, &config),
    }
}

fn cmd_auth(env: Environment) -> anyhow::Result<()> {
    let token = Token::from_env()?;
    let client = Client::new(env, token);
    eprintln!("Verifying auth against {} environment...", env_label(env));
    client.verify_auth()
}

fn cmd_build(config: &std::path::Path, out: Option<&std::path::Path>) -> anyhow::Result<()> {
    let invoice = load_invoice(config)
        .with_context(|| format!("loading invoice from {}", config.display()))?;
    let xml = fa3::render(&invoice);

    match out {
        Some(path) => {
            std::fs::write(path, &xml)
                .with_context(|| format!("writing XML to {}", path.display()))?;
            eprintln!("Wrote FA(3) XML to {}", path.display());
        }
        None => println!("{xml}"),
    }

    eprintln!(
        "Invoice {}: net {}, VAT {}, gross {} {}",
        invoice.number,
        invoice.total_net(),
        invoice.total_vat(),
        invoice.total_gross(),
        invoice.currency
    );
    Ok(())
}

fn cmd_issue(env: Environment, config: &std::path::Path) -> anyhow::Result<()> {
    let invoice = load_invoice(config)
        .with_context(|| format!("loading invoice from {}", config.display()))?;
    let xml = fa3::render(&invoice);

    let token = Token::from_env()?;
    let client = Client::new(env, token);

    if env.is_production() {
        eprintln!(
            "WARNING: issuing invoice {} to PRODUCTION. This is legally binding.",
            invoice.number
        );
    } else {
        eprintln!(
            "Issuing invoice {} to {} environment.",
            invoice.number,
            env_label(env)
        );
    }

    let reference = client.submit(&xml)?;
    println!("Submitted. Reference: {reference}");
    Ok(())
}

fn env_label(env: Environment) -> &'static str {
    if env.is_production() {
        "PRODUCTION"
    } else {
        "TEST"
    }
}
