use std::sync::Arc;

use crate::render::{RenderPatchsetRequest, RenderServiceApi, ShellRenderService};
use crate::render_prefs::{CoverRenderer, PatchRenderer};

use crate::infrastructure::shell::OsShell;

#[test]
fn shell_render_service_produces_one_preview_per_patch() {
    let svc: Arc<dyn RenderServiceApi> = Arc::new(ShellRenderService::new(Arc::new(OsShell)));
    let raw = vec!["subject\n\nbody\n---\n+line\n".to_string()];
    let request = RenderPatchsetRequest::new(raw, PatchRenderer::Default, CoverRenderer::Default);
    let out = svc
        .render_patchset_preview(request)
        .expect("default renderers should not spawn");
    assert_eq!(out.entries.len(), 1);
    assert!(out.entries[0].rendered_text.contains("---"));
}

#[test]
fn default_patch_renderer_colours_diff_lines() {
    let out = crate::render::patch_renderer::render_patch_preview(
        &OsShell,
        "@@ -1 +1 @@\n-old\n+new\n ctx\n",
        &PatchRenderer::Default,
    )
    .unwrap();
    assert_eq!(
        out,
        "\x1b[36m@@ -1 +1 @@\x1b[0m\n\x1b[31m-old\x1b[0m\n\x1b[32m+new\x1b[0m\n ctx\n"
    );
}
