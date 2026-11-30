use std::io::{self, Write};
use std::process::{Command, ExitCode};

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use colored::Colorize;
use ungravity_core::doctor::{self, CheckStatus};
use ungravity_core::launcher;
use ungravity_core::metadata::ProfileKind;
use ungravity_core::process;
use ungravity_core::profile::{self, CreateProfileOptions};
use ungravity_core::shortcut;
use ungravity_core::sync::{self, SyncOptions};
use ungravity_core::template;

#[derive(Parser)]
#[command(
    name = "ungravity",
    version,
    about = "Run multiple isolated Antigravity IDE & agy CLI profiles simultaneously",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new isolated profile
    New {
        name: String,
        #[arg(long)]
        auth_only: bool,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        color: Option<String>,
        #[arg(long)]
        emoji: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        no_shortcut: bool,
    },
    /// Launch Antigravity IDE with a profile
    Launch {
        profile: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Run `agy` CLI with a profile's isolated account & keychain
    Cli {
        profile: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Open a terminal pre-configured for a profile's `agy` CLI
    Terminal { profile: String },
    /// Show status of all profiles
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Alias for `status`
    List {
        #[arg(long)]
        json: bool,
    },
    /// Stop running IDE/CLI processes for a profile
    Stop { profile: String },
    /// Clone an existing profile
    Clone { source: String, target: String },
    /// Rename a profile
    Rename { old_name: String, new_name: String },
    /// Delete a profile
    Delete {
        profile: String,
        #[arg(short, long)]
        yes: bool,
    },
    /// Sync settings, keybindings, snippets, GEMINI.md or extensions between profiles
    Sync {
        source: String,
        target: String,
        #[arg(long)]
        settings: bool,
        #[arg(long)]
        keybindings: bool,
        #[arg(long)]
        snippets: bool,
        #[arg(long)]
        gemini: bool,
        #[arg(long)]
        extensions: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Manage profile templates
    Template {
        #[command(subcommand)]
        action: TemplateAction,
    },
    /// Create or rebuild the OS launcher shortcut for a profile
    Shortcut { profile: String },
    /// Run environment & profile diagnostics
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Generate shell completion script
    Completion { shell: Shell },
    /// Launch the Ungravity Desktop / Menu Bar app
    App,
}

#[derive(Subcommand)]
enum TemplateAction {
    Save { profile: String, name: String },
    List,
    Delete { name: String },
}

const KNOWN_SUBCOMMANDS: &[&str] = &[
    "new",
    "launch",
    "cli",
    "terminal",
    "status",
    "list",
    "stop",
    "clone",
    "rename",
    "delete",
    "sync",
    "template",
    "shortcut",
    "doctor",
    "completion",
    "app",
    "help",
    "-h",
    "--help",
    "-V",
    "--version",
];

fn main() -> ExitCode {
    let mut raw_args: Vec<String> = std::env::args().collect();

    // Backwards-compatible shorthand: `ungravity <profile> [args...]` -> `ungravity launch <profile> [args...]`
    if raw_args.len() >= 2 && !KNOWN_SUBCOMMANDS.contains(&raw_args[1].as_str()) {
        raw_args.insert(1, "launch".to_string());
    }

    let cli = Cli::parse_from(raw_args);

    match run(cli) {
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("{} {}", "Error:".red().bold(), err);
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> ungravity_core::Result<i32> {
    match cli.command {
        Commands::New {
            name,
            auth_only,
            from,
            color,
            emoji,
            description,
            no_shortcut,
        } => {
            let info = profile::create_profile(
                &name,
                CreateProfileOptions {
                    auth_only,
                    from_template: from,
                    color,
                    emoji,
                    description,
                    create_shortcut: !no_shortcut,
                },
            )?;
            println!(
                "{} Created profile {} ({})",
                "✓".green().bold(),
                info.metadata.name.bold(),
                match info.metadata.kind {
                    ProfileKind::AuthOnly => "auth-only",
                    ProfileKind::Full => "full",
                }
            );
            Ok(0)
        }
        Commands::Launch { profile, args } => {
            launcher::launch_ide(&profile, &args)?;
            println!("{} Launched Antigravity profile '{}'", "✓".green().bold(), profile);
            Ok(0)
        }
        Commands::Cli { profile, args } => launcher::launch_cli(&profile, &args),
        Commands::Terminal { profile } => {
            launcher::open_in_terminal(&profile)?;
            Ok(0)
        }
        Commands::Status { json } | Commands::List { json } => {
            let profiles = profile::list_profiles()?;
            if json {
                println!("{}", serde_json::to_string_pretty(&profiles)?);
                return Ok(0);
            }
            if profiles.is_empty() {
                println!("No profiles yet. Run: {}", "ungravity new work".cyan());
                return Ok(0);
            }
            println!(
                "{:<18} {:<10} {:<10} {:<24} {:<8}",
                "PROFILE".bold(),
                "STATUS".bold(),
                "TYPE".bold(),
                "ACCOUNT".bold(),
                "SIZE".bold()
            );
            println!("{}", "-".repeat(74).dimmed());
            for p in profiles {
                let status = if let Some(ref run) = p.running {
                    format!("running ({})", run.pid).green().to_string()
                } else {
                    "stopped".dimmed().to_string()
                };
                let kind = match p.metadata.kind {
                    ProfileKind::AuthOnly => "auth-only",
                    ProfileKind::Full => "full",
                };
                let email = p.metadata.email.as_deref().unwrap_or("-");
                println!(
                    "{} {:<15} {:<10} {:<10} {:<24} {:<8}",
                    p.metadata.emoji,
                    p.metadata.name,
                    status,
                    kind,
                    email,
                    p.size_human
                );
            }
            Ok(0)
        }
        Commands::Stop { profile } => {
            let count = process::stop_profile(&profile)?;
            println!(
                "{} Stopped {} process(es) for '{}'",
                "✓".green().bold(),
                count,
                profile
            );
            Ok(0)
        }
        Commands::Clone { source, target } => {
            profile::clone_profile(&source, &target)?;
            println!("{} Cloned '{}' -> '{}'", "✓".green().bold(), source, target);
            Ok(0)
        }
        Commands::Rename { old_name, new_name } => {
            profile::rename_profile(&old_name, &new_name)?;
            println!("{} Renamed '{}' -> '{}'", "✓".green().bold(), old_name, new_name);
            Ok(0)
        }
        Commands::Delete { profile, yes } => {
            if !yes {
                print!("Delete profile '{}'? [y/N] ", profile);
                io::stdout().flush()?;
                let mut answer = String::new();
                io::stdin().read_line(&mut answer)?;
                if !matches!(answer.trim().to_lowercase().as_str(), "y" | "yes") {
                    println!("Cancelled.");
                    return Ok(0);
                }
            }
            profile::delete_profile(&profile)?;
            println!("{} Deleted profile '{}'", "✓".green().bold(), profile);
            Ok(0)
        }
        Commands::Sync {
            source,
            target,
            settings,
            keybindings,
            snippets,
            gemini,
            extensions,
            dry_run,
        } => {
            let report = sync::sync_profiles(
                &source,
                &target,
                SyncOptions {
                    settings,
                    keybindings,
                    snippets,
                    gemini,
                    extensions,
                    dry_run,
                },
            )?;
            println!(
                "{} Sync {} -> {} {}",
                "→".cyan().bold(),
                report.source,
                report.target,
                if report.dry_run { "(dry-run)".yellow().to_string() } else { String::new() }
            );
            for item in report.items {
                println!("  • {:<16} {}", item.item, item.status);
            }
            Ok(0)
        }
        Commands::Template { action } => match action {
            TemplateAction::Save { profile, name } => {
                let tpl = template::save_template(&profile, &name)?;
                println!("{} Saved template '{}' ({})", "✓".green().bold(), tpl.name, tpl.size_human);
                Ok(0)
            }
            TemplateAction::List => {
                let list = template::list_templates()?;
                if list.is_empty() {
                    println!("No templates found.");
                } else {
                    for t in list {
                        println!("• {:<20} {}", t.name, t.size_human.dimmed());
                    }
                }
                Ok(0)
            }
            TemplateAction::Delete { name } => {
                template::delete_template(&name)?;
                println!("{} Deleted template '{}'", "✓".green().bold(), name);
                Ok(0)
            }
        },
        Commands::Shortcut { profile } => {
            let path = shortcut::create_shortcut(&profile)?;
            println!("{} Shortcut ready: {}", "✓".green().bold(), path.display());
            Ok(0)
        }
        Commands::Doctor { json } => {
            let checks = doctor::run_doctor();
            if json {
                println!("{}", serde_json::to_string_pretty(&checks)?);
                return Ok(0);
            }
            for c in checks {
                let icon = match c.status {
                    CheckStatus::Ok => "✓".green().bold(),
                    CheckStatus::Warn => "!".yellow().bold(),
                    CheckStatus::Error => "✗".red().bold(),
                };
                println!("{} {:<20} {}", icon, c.label.bold(), c.detail);
            }
            Ok(0)
        }
        Commands::Completion { shell } => {
            let mut cmd = Cli::command();
            generate(shell, &mut cmd, "ungravity", &mut io::stdout());
            Ok(0)
        }
        Commands::App => {
            #[cfg(target_os = "macos")]
            {
                let _ = Command::new("open").arg("-a").arg("Ungravity").spawn();
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = Command::new("ungravity-app").spawn();
            }
            Ok(0)
        }
    }
}
