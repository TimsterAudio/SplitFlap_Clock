// No console window on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod alarm;
mod app;
mod autostart;
mod cities;
mod desktops;
mod flap;
mod icon;
mod lighting;
mod places;
mod rng;
mod sky;
mod sound;

fn main() -> eframe::Result {
    autostart::refresh();
    let saved = app::saved_at_start();
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Split-Flap Clock")
            .with_app_id(app::APP_ID)
            .with_decorations(!saved.frameless)
            .with_inner_size([520.0, 260.0])
            .with_min_inner_size([160.0, 80.0])
            .with_icon(egui::IconData {
                rgba: icon::pixels(),
                width: icon::SIZE,
                height: icon::SIZE,
            }),
        event_loop_builder: event_loop_builder(),
        // The clock paces its own frames, about sixty a second at most
        // while anything moves. Waiting for the screen's refresh as well
        // keeps some graphics drivers busy on the processor the whole
        // time, NVIDIA's OpenGL driver on Windows among them.
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: false,
            ..Default::default()
        },
        ..Default::default()
    };
    #[cfg(windows)]
    let directx =
        saved.graphics == app::Graphics::DirectX && std::env::var_os(OPENGL_AFTER_ALL).is_none();
    #[cfg(windows)]
    if directx {
        options.renderer = eframe::Renderer::Wgpu;
        options.wgpu_options = directx::options();
    }
    let result = eframe::run_native(
        "Split-Flap Clock",
        options,
        Box::new(|cc| Ok(Box::new(app::ClockApp::new(cc)))),
    );
    // DirectX wouldn't start, or would only have drawn on the processor:
    // start again with OpenGL.
    #[cfg(windows)]
    if directx && result.is_err() {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe)
                .env(OPENGL_AFTER_ALL, "1")
                .spawn();
            return Ok(());
        }
    }
    result
}

/// Set for a clock started again with OpenGL when DirectX wouldn't do.
#[cfg(windows)]
const OPENGL_AFTER_ALL: &str = "SPLITFLAP_OPENGL";

/// Drawing with DirectX 12 on Windows, on a graphics card: one that only
/// draws on the processor, as Windows offers where the card has no DirectX
/// 12 driver, would be heavier than OpenGL, so it's refused.
#[cfg(windows)]
mod directx {
    use std::sync::Arc;

    use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
    use eframe::wgpu;

    pub fn options() -> WgpuConfiguration {
        let mut setup = WgpuSetupCreateNew::without_display_handle();
        setup.instance_descriptor.backends = wgpu::Backends::DX12;
        setup.native_adapter_selector = Some(Arc::new(|adapters, surface| {
            adapters
                .iter()
                .filter(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
                .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
                .max_by_key(|a| a.get_info().device_type == wgpu::DeviceType::DiscreteGpu)
                .cloned()
                .ok_or_else(|| "No graphics card to draw with DirectX 12".to_string())
        }));
        WgpuConfiguration {
            wgpu_setup: WgpuSetup::CreateNew(setup),
            ..Default::default()
        }
    }
}

/// On Linux the clock runs as an X11 window wherever X11 is there, XWayland
/// included: Wayland doesn't let apps keep themselves on top or on every
/// workspace.
#[cfg(target_os = "linux")]
fn event_loop_builder() -> Option<eframe::EventLoopBuilderHook> {
    use winit::platform::x11::EventLoopBuilderExtX11;
    let x11 = std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty());
    x11.then(|| {
        Box::new(|b: &mut eframe::EventLoopBuilder<_>| {
            b.with_x11();
        }) as eframe::EventLoopBuilderHook
    })
}

#[cfg(not(target_os = "linux"))]
fn event_loop_builder() -> Option<eframe::EventLoopBuilderHook> {
    None
}
