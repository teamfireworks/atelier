use anyhow::Context as _;
use eframe::wgpu;
use ror::{
    render::{Renderer, ViewRequest},
    scene::Scene,
};
use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread,
};

pub struct RenderedFrame {
    texture: Option<wgpu::Texture>,
    renderer: Arc<Renderer>,
}

impl RenderedFrame {
    pub fn texture(&self) -> &wgpu::Texture {
        self.texture
            .as_ref()
            .expect("frame texture taken before drop")
    }
}

impl Drop for RenderedFrame {
    fn drop(&mut self) {
        if let Some(texture) = self.texture.take() {
            self.renderer.give_back(texture);
        }
    }
}

struct Job {
    scene: Arc<Scene>,
    view: ViewRequest,
}

impl Job {
    fn render(&self, renderer: &Arc<Renderer>) -> anyhow::Result<RenderedFrame> {
        let (images, _) = renderer.render(&self.scene, std::slice::from_ref(&self.view))?;
        let texture = images
            .into_iter()
            .next()
            .and_then(|image| image.texture)
            .context("render returned no texture")?;

        Ok(RenderedFrame {
            texture: Some(texture),
            renderer: renderer.clone(),
        })
    }
}

struct Worker {
    renderer: Arc<Renderer>,
    jobs: Receiver<Job>,
    frames: Sender<anyhow::Result<RenderedFrame>>,
    egui: egui::Context,
}

impl Worker {
    fn run(self) {
        while let Ok(mut job) = self.jobs.recv() {
            while let Ok(newer) = self.jobs.try_recv() {
                job = newer;
            }

            if self.frames.send(job.render(&self.renderer)).is_err() {
                break;
            }
            self.egui.request_repaint();
        }
    }
}

pub struct RenderThread {
    jobs: Sender<Job>,
    frames: Receiver<anyhow::Result<RenderedFrame>>,
}

impl RenderThread {
    pub fn new(renderer: Arc<Renderer>, egui: egui::Context) -> Self {
        let (jobs, job_receiver) = mpsc::channel();
        let (frame_sender, frames) = mpsc::channel();

        let worker = Worker {
            renderer,
            jobs: job_receiver,
            frames: frame_sender,
            egui,
        };

        thread::Builder::new()
            .name("viewport_render".into())
            .spawn(move || worker.run())
            .expect("failed to spawn viewport render thread");

        Self { jobs, frames }
    }

    pub fn submit(&self, scene: Arc<Scene>, view: ViewRequest) {
        if self.jobs.send(Job { scene, view }).is_err() {
            log::error!("viewport render thread has stopped");
        }
    }

    pub fn latest(&self) -> Option<anyhow::Result<RenderedFrame>> {
        self.frames.try_iter().last()
    }
}
