mod app;
mod build;
mod dialogs;
mod history;
mod panels;
mod play;
mod style;
mod tabs;

/// Picks the rendering backend.
///
/// OpenGL (glow) is the default because wgpu may fail to configure a surface on
/// hybrid-GPU Wayland systems. Set `ALT_RENDERER=wgpu` to opt back in.
fn renderer() -> eframe::Renderer {
    match std::env::var("ALT_RENDERER") {
        Ok(value) if value.eq_ignore_ascii_case("wgpu") => eframe::Renderer::Wgpu,
        _ => eframe::Renderer::Glow,
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ALTernative Engine")
            .with_inner_size([1600.0, 900.0])
            .with_min_inner_size([960.0, 600.0])
            .with_maximized(true),
        renderer: renderer(),
        ..Default::default()
    };

    eframe::run_native(
        "ALTernative Engine",
        options,
        Box::new(|cc| {
            style::apply(&cc.egui_ctx);
            Ok(Box::new(app::EditorApp::new(cc)))
        }),
    )
}
