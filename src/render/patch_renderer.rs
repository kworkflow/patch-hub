use color_eyre::{eyre::eyre, Result};
use tracing::{event, Level};

use crate::{
    infrastructure::shell::{ShellCommand, ShellTrait},
    render_prefs::PatchRenderer,
};

/// Cleans patch contents before rendering for preview. Currently, it only trims
/// the trailing signature delimiter (the `--` at the end of the patch) if it
/// exists, as it is incorrectly rendered as a deletion by diff renderers.
fn clean_patch_for_preview(patch: &str) -> String {
    let lines: Vec<&str> = patch.lines().collect();

    if let Some(sig_pos) = lines.iter().position(|&line| line.trim() == "--") {
        lines[..sig_pos].join("\n")
    } else {
        patch.to_string()
    }
}

/// Colours diff lines with ANSI escapes, so the default renderer needs no
/// external tool: additions green, deletions red, hunk headers cyan.
fn default_patch_renderer(patch: &str) -> String {
    clean_patch_for_preview(patch)
        .lines()
        .map(|line| match line {
            l if l.starts_with("+++") || l.starts_with("---") => format!("\x1b[1m{l}\x1b[0m\n"),
            l if l.starts_with('+') => format!("\x1b[32m{l}\x1b[0m\n"),
            l if l.starts_with('-') => format!("\x1b[31m{l}\x1b[0m\n"),
            l if l.starts_with("@@") => format!("\x1b[36m{l}\x1b[0m\n"),
            l => format!("{l}\n"),
        })
        .collect()
}

pub fn render_patch_preview(
    shell: &dyn ShellTrait,
    raw: &str,
    renderer: &PatchRenderer,
) -> Result<String> {
    let text = match renderer {
        PatchRenderer::Default => Ok(default_patch_renderer(raw)),
        PatchRenderer::Bat => bat_patch_renderer(shell, raw),
        PatchRenderer::Delta => delta_patch_renderer(shell, raw),
        PatchRenderer::DiffSoFancy => diff_so_fancy_renderer(shell, raw),
    }?;

    Ok(text)
}

/// Renders a patch using the `bat` command line tool.
///
/// # Errors
///
/// If bat isn't installed or if the command fails, an error will be returned.
///
/// # Tests
///
/// [tests::test_bat_patch_renderer]
fn bat_patch_renderer(shell: &dyn ShellTrait, patch: &str) -> Result<String> {
    let cleaned_patch = clean_patch_for_preview(patch);

    let cmd = ShellCommand::new("bat").args(["-pp", "-f", "-l", "patch"]);

    let out = shell
        .execute_with_stdin(&cmd, cleaned_patch.as_bytes())
        .map_err(|e| {
            event!(Level::ERROR, "Failed to spawn bat for patch preview: {}", e);
            eyre!(e)
        })?;

    Ok(String::from_utf8(out.stdout)?)
}

/// Renders a patch using the `delta` command line tool.
///
/// # Errors
///
/// If delta isn't installed or if the command fails, an error will be returned.
///
/// # Tests
///
/// [tests::test_delta_patch_renderer]
fn delta_patch_renderer(shell: &dyn ShellTrait, patch: &str) -> Result<String> {
    let cleaned_patch = clean_patch_for_preview(patch);

    let cmd = ShellCommand::new("delta").args([
        "--pager",
        "less",
        "--no-gitconfig",
        "--paging",
        "never",
        "-w",
        "130",
    ]);

    let out = shell
        .execute_with_stdin(&cmd, cleaned_patch.as_bytes())
        .map_err(|e| {
            event!(
                Level::ERROR,
                "Failed to spawn delta for patch preview: {}",
                e
            );
            eyre!(e)
        })?;

    Ok(String::from_utf8(out.stdout)?)
}

/// Renders a patch using the `diff-so-fancy` command line tool.
///
/// # Errors
///
/// If diff-so-fancy isn't installed or if the command fails, an error will be returned.
///
/// # Tests
///
/// [tests::test_diff_so_fancy_renderer]
fn diff_so_fancy_renderer(shell: &dyn ShellTrait, patch: &str) -> Result<String> {
    let cleaned_patch = clean_patch_for_preview(patch);

    let cmd = ShellCommand::new("diff-so-fancy");

    let out = shell
        .execute_with_stdin(&cmd, cleaned_patch.as_bytes())
        .map_err(|e| {
            event!(
                Level::ERROR,
                "Failed to spawn diff-so-fancy for patch preview: {}",
                e
            );
            eyre!(e)
        })?;

    Ok(String::from_utf8(out.stdout)?)
}
