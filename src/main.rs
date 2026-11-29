//! `kampay`: a patient's own bills from KAM Technologies' Patient Payment
//! Center (`paymentcenter.kamtechnologies.com`), the payment site several
//! medical billing companies send their patients to.
//!
//! This release is the standard surface only: `config`, `info`,
//! `completions` and `self-update`. The readers wait on a statement to map
//! the site against (docs/api.md, *Status*), so `info` lists no reader and
//! no command signs in or sends a request to the site.

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use pk_cli_config::ConfigStore;
use pk_cli_core::info::{AuthInfo, CliInfo};
use pk_cli_core::{output, CliError, CommonArgs};
use pk_cli_selfupdate::{SelfUpdateArgs, Updater};
use serde::{Deserialize, Serialize};

const BIN: &str = "kampay";
const REPO: &str = "own-your-health/kampay-cli";
const CONFIG_KEYS: &str = "biller";

/// Read your own bills from KAM Technologies' Patient Payment Center.
/// Unofficial; not affiliated with KAM Technologies. Read-only.
#[derive(Parser, Debug)]
#[command(
    name = BIN,
    version,
    long_version = pk_cli_core::version!(),
    about,
    long_about = None
)]
struct Cli {
    #[command(flatten)]
    common: CommonArgs,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Non-secret settings: the config file and the biller it names.
    #[command(subcommand)]
    Config(ConfigCmd),
    /// Update to the latest release from GitHub.
    SelfUpdate(SelfUpdateArgs),
    /// Print a shell completion script.
    Completions { shell: Shell },
    /// Machine-readable capability discovery (cli-info/v1).
    Info,
}

#[derive(Subcommand, Debug)]
enum ConfigCmd {
    /// Print the resolved config file path.
    Path,
    /// Show the effective configuration.
    Show,
    /// Set a config key (`config set biller <NAME>`).
    Set { key: String, value: String },
    /// Remove a config key.
    Unset { key: String },
}

/// The local settings. The biller is the billing company whose statements
/// send the patient to the Patient Payment Center; it lives only here, never
/// in the repository.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    biller: Option<String>,
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(&cli) {
        std::process::exit(output::fail(&e, cli.common.json));
    }
}

fn run(cli: &Cli) -> Result<(), CliError> {
    match &cli.command {
        Command::Config(cmd) => config(cli, cmd, &ConfigStore::new(BIN)),
        Command::SelfUpdate(args) => Updater {
            repo: REPO.into(),
            binary: BIN.into(),
            target: env!("BUILD_TARGET").into(),
            current: env!("CARGO_PKG_VERSION").into(),
        }
        .run(args, cli.common.json, cli.common.quiet),
        Command::Completions { shell } => {
            clap_complete::generate(*shell, &mut Cli::command(), BIN, &mut std::io::stdout());
            Ok(())
        }
        Command::Info => {
            let info = CliInfo::new(
                BIN,
                env!("CARGO_PKG_VERSION"),
                &format!("https://github.com/{REPO}"),
                AuthInfo {
                    required: false,
                    method: "none".into(),
                    login_hint: None,
                },
                &[],
            )
            .with_build(pk_cli_core::build_info!());
            output::json(&serde_json::to_value(&info).expect("CliInfo serializes to JSON"));
            Ok(())
        }
    }
}

fn config(cli: &Cli, cmd: &ConfigCmd, store: &ConfigStore) -> Result<(), CliError> {
    let unknown = |other: &str| CliError::Usage(format!("unknown config key `{other}` (known: {CONFIG_KEYS})"));
    match cmd {
        ConfigCmd::Path => {
            println!("{}", store.path()?.display());
            Ok(())
        }
        ConfigCmd::Show => {
            let cfg: Config = store.load()?;
            let v = serde_json::to_value(&cfg).unwrap_or_default();
            if cli.common.json {
                output::json(&v);
            } else {
                output::render(&v);
            }
            Ok(())
        }
        ConfigCmd::Set { key, value } => {
            let mut cfg: Config = store.load()?;
            match key.as_str() {
                "biller" => {
                    let value = value.trim();
                    if value.is_empty() {
                        return Err(CliError::Usage("`biller` takes a name".into()));
                    }
                    cfg.biller = Some(value.to_string());
                }
                other => return Err(unknown(other)),
            }
            store.save(&cfg)
        }
        ConfigCmd::Unset { key } => {
            let mut cfg: Config = store.load()?;
            match key.as_str() {
                "biller" => cfg.biller = None,
                other => return Err(unknown(other)),
            }
            store.save(&cfg)
        }
    }
}
