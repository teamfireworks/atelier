use std::sync::Arc;

#[derive(Clone)]
pub struct Graphics {
    pub renderer: Arc<ror::render::Renderer>,
    pub render_state: eframe::egui_wgpu::RenderState,
}

impl Graphics {
    pub fn new(
        gpu: Arc<ror::render::gpu::Gpu>,
        cc: &eframe::CreationContext<'_>,
        assets: ror_assets::AssetConfig,
    ) -> anyhow::Result<Self> {
        let render_state = cc
            .wgpu_render_state
            .clone()
            .ok_or_else(|| anyhow::anyhow!("eframe isn't using the wgpu renderer"))?;

        let renderer = ror::render::Renderer::new(gpu, ror_assets::Assets::new(assets))?;

        Ok(Self {
            renderer: Arc::new(renderer),
            render_state,
        })
    }
}
