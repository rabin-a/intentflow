use crate::commands::find_project_root;
use owo_colors::OwoColorize;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

const HOOK_SCRIPT: &str = r#"#!/bin/sh
# --- intentflow pre-commit hook start ---
# Warns if timeline.md has not been updated in this commit.
# Bypass with: git commit --no-verify

INTENTFLOW_DIR=""
# Walk up to find .intentflow/
DIR="$(pwd)"
while [ "$DIR" != "/" ]; do
    if [ -d "$DIR/.intentflow" ]; then
        INTENTFLOW_DIR="$DIR/.intentflow"
        break
    fi
    DIR="$(dirname "$DIR")"
done

if [ -z "$INTENTFLOW_DIR" ]; then
    exit 0
fi

# Check if timeline.md is staged
if ! git diff --cached --name-only | grep -q ".intentflow/timeline.md"; then
    echo ""
    echo "  ⚠ intentflow: timeline.md was not updated in this commit."
    echo "  Consider running: intentflow update timeline"
    echo "  (bypass with --no-verify)"
    echo ""
fi
# --- intentflow pre-commit hook end ---
"#;

const HOOK_START: &str = "# --- intentflow pre-commit hook start ---";
const HOOK_END: &str = "# --- intentflow pre-commit hook end ---";

pub fn install() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let project_root = find_project_root(&cwd)?;
    let hooks_dir = project_root.join(".git/hooks");
    let hook_path = hooks_dir.join("pre-commit");

    if !hooks_dir.exists() {
        fs::create_dir_all(&hooks_dir)?;
    }

    // Check if there's an existing pre-commit hook
    if hook_path.exists() {
        let existing = fs::read_to_string(&hook_path)?;
        if existing.contains(HOOK_START) {
            println!("{} intentflow hook already installed", "✓".green().bold());
            return Ok(());
        }
        // Append to existing hook
        let combined = format!("{existing}\n{HOOK_SCRIPT}");
        fs::write(&hook_path, combined)?;
    } else {
        fs::write(&hook_path, HOOK_SCRIPT)?;
    }

    // Make executable
    let mut perms = fs::metadata(&hook_path)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&hook_path, perms)?;

    println!(
        "{} Pre-commit hook installed at {}",
        "✓".green().bold(),
        hook_path.display().to_string().dimmed()
    );

    Ok(())
}

pub fn uninstall() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let project_root = find_project_root(&cwd)?;
    let hook_path = project_root.join(".git/hooks/pre-commit");

    if !hook_path.exists() {
        println!("{} No pre-commit hook found", "!".yellow().bold());
        return Ok(());
    }

    let content = fs::read_to_string(&hook_path)?;
    if !content.contains(HOOK_START) {
        println!(
            "{} Pre-commit hook exists but was not installed by intentflow",
            "!".yellow().bold()
        );
        return Ok(());
    }

    // If the hook is entirely ours, remove the file
    // Otherwise, remove just our section
    let cleaned = remove_hook_section(&content);
    if cleaned.trim().is_empty() || cleaned.trim() == "#!/bin/sh" {
        fs::remove_file(&hook_path)?;
    } else {
        fs::write(&hook_path, cleaned)?;
    }

    println!("{} Pre-commit hook uninstalled", "✓".green().bold());

    Ok(())
}

fn remove_hook_section(content: &str) -> String {
    let mut result = String::new();
    let mut skip = false;

    for line in content.lines() {
        if line.contains(HOOK_START) {
            skip = true;
            continue;
        }
        if line.contains(HOOK_END) {
            skip = false;
            continue;
        }
        if !skip {
            result.push_str(line);
            result.push('\n');
        }
    }

    result
}
