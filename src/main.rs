mod commands;
mod config;
mod error;
mod templates;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "intentflow",
    version,
    about = "AI-agent and human shared memory layer for project intent"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create .intentflow/ with template files
    Init,

    /// Output all docs as structured context for agents
    Load {
        /// Output format
        #[arg(long, default_value = "markdown", value_parser = ["markdown", "json"])]
        format: String,
    },

    /// Print current-state + recent timeline
    Status,

    /// Print file-intent doc for a file (human-friendly, with colors)
    Explain {
        /// File path to explain (fuzzy matched against file-intents)
        file: String,
    },

    /// Manage git pre-commit hook
    Hook {
        #[command(subcommand)]
        action: HookAction,
    },

    /// Append timeline entry
    Update {
        #[command(subcommand)]
        target: UpdateTarget,
    },

    /// Read file intent (machine-friendly, raw stdout)
    #[command(name = "get-intent")]
    GetIntent {
        /// File path (fuzzy matched against file-intents)
        file: String,
    },

    /// Create or overwrite a file intent document
    #[command(name = "set-intent")]
    SetIntent {
        /// File path (e.g. src/main.rs)
        file: String,
        /// Intent content
        text: String,
    },

    /// Print vision.md (machine-friendly, raw stdout)
    #[command(name = "get-vision")]
    GetVision,

    /// Append to vision.md
    #[command(name = "update-vision")]
    UpdateVision {
        /// Text to append
        patch: String,
    },

    /// Print architecture.md (machine-friendly, raw stdout)
    #[command(name = "get-architecture")]
    GetArchitecture,

    /// Append to architecture.md
    #[command(name = "update-architecture")]
    UpdateArchitecture {
        /// Text to append
        patch: String,
    },

    /// Append a single-string entry to the timeline
    #[command(name = "append-timeline")]
    AppendTimeline {
        /// Timeline entry text
        entry: String,
    },

    /// Validate .intentflow/ structure and content
    Validate,

    /// Install/uninstall intentflow skill into AI agent config files
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },

    /// Scan project and generate file-intent stubs for source files
    Scan {
        /// Specific paths to scan (default: project root)
        #[arg(trailing_var_arg = true)]
        paths: Vec<String>,

        /// File extensions to include (comma-separated, e.g. rs,ts,py)
        #[arg(long)]
        ext: Option<String>,

        /// Overwrite existing file-intent stubs
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum SkillAction {
    /// Install skill into AI agent config files
    Install {
        /// Only install for a specific tool (claude, cursor, copilot, aider)
        #[arg(long)]
        only: Option<String>,
    },
    /// Remove skill content from AI agent config files
    Uninstall,
}

#[derive(Subcommand)]
enum HookAction {
    /// Install git pre-commit hook
    Install,
    /// Uninstall git pre-commit hook
    Uninstall,
}

#[derive(Subcommand)]
enum UpdateTarget {
    /// Append an entry to the timeline
    Timeline {
        /// What changed
        #[arg(short, long)]
        change: Option<String>,

        /// Why it changed
        #[arg(short, long)]
        reason: Option<String>,

        /// What it impacts
        #[arg(short, long)]
        impact: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init => commands::init::run(),
        Commands::Load { format } => commands::load::run(&format),
        Commands::Status => commands::status::run(),
        Commands::Explain { file } => commands::explain::run(&file),
        Commands::Hook { action } => match action {
            HookAction::Install => commands::hook::install(),
            HookAction::Uninstall => commands::hook::uninstall(),
        },
        Commands::Update { target } => match target {
            UpdateTarget::Timeline {
                change,
                reason,
                impact,
            } => commands::update::run_timeline(change, reason, impact),
        },
        Commands::GetIntent { file } => commands::get_intent::run(&file),
        Commands::SetIntent { file, text } => commands::set_intent::run(&file, &text),
        Commands::GetVision => commands::vision::get(),
        Commands::UpdateVision { patch } => commands::vision::update(&patch),
        Commands::GetArchitecture => commands::architecture::get(),
        Commands::UpdateArchitecture { patch } => commands::architecture::update(&patch),
        Commands::AppendTimeline { entry } => commands::append_timeline::run(&entry),
        Commands::Validate => commands::validate::run(),
        Commands::Skill { action } => match action {
            SkillAction::Install { only } => commands::skill::install(only.as_deref()),
            SkillAction::Uninstall => commands::skill::uninstall(),
        },
        Commands::Scan { paths, ext, force } => commands::scan::run(&paths, ext.as_deref(), force),
    };

    if let Err(e) = result {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
