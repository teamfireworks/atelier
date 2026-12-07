use atelier::App;
use eframe::egui_wgpu;
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let gpu = Arc::new(ror::render::gpu::Gpu::new().expect("no usable GPU"));
    gpu.device.set_device_lost_callback(|reason, message| {
        log::error!("lost gpu device: {reason:?}: {message}");
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(App::NAME)
            .with_app_id(App::ID),

        renderer: eframe::Renderer::Wgpu,
        wgpu_options: egui_wgpu::WgpuConfiguration {
            wgpu_setup: egui_wgpu::WgpuSetup::Existing(egui_wgpu::WgpuSetupExisting {
                instance: gpu.instance.clone(),
                adapter: gpu.adapter.clone(),
                device: gpu.device.clone(),
                queue: gpu.queue.clone(),
            }),
            ..Default::default()
        },

        ..Default::default()
    };

    eframe::run_native(
        App::NAME,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, gpu)?))),
    )
    .map_err(anyhow::Error::new)
}
