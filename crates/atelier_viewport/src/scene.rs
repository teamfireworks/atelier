use atelier_place::{Place, version::DomVersion};
use ror::scene::{Playback, Scene, extract::extract, load::Document};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub struct CachedScene {
    pub scene: Arc<Scene>,
    pub document: Document,
}

impl CachedScene {
    const PREWARM: f32 = 10.0;

    pub fn build(place: &Place) -> Self {
        Self::from_dom(place.to_weak_dom())
    }

    pub fn from_dom(dom: rbx_dom_weak::WeakDom) -> Self {
        let document = Self::document(dom);
        let scene = Arc::new(extract(&document));
        Self { scene, document }
    }

    fn document(dom: rbx_dom_weak::WeakDom) -> Document {
        let workspace = Self::service(&dom, "Workspace");
        let lighting = Self::service(&dom, "Lighting");
        let material_service = Self::service(&dom, "MaterialService");

        let roots = workspace
            .and_then(|workspace| dom.get_by_ref(workspace))
            .map(|workspace| {
                workspace
                    .children()
                    .iter()
                    .copied()
                    .filter(|&r| {
                        dom.get_by_ref(r)
                            .is_some_and(|i| !matches!(&*i.class, "Terrain" | "Camera"))
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut document = Document::new(dom);
        document.is_place = true;
        document.roots = roots;
        document.lighting = lighting;
        document.material_service = material_service;
        document
    }

    fn service(dom: &rbx_dom_weak::WeakDom, class_name: &str) -> Option<rbx_dom_weak::types::Ref> {
        dom.root()
            .children()
            .iter()
            .copied()
            .find(|&r| dom.get_by_ref(r).is_some_and(|i| i.class == class_name))
    }

    pub fn animated(&self) -> bool {
        !self.scene.particles.is_empty()
    }

    pub fn at_time(&self, time: f32) -> Arc<Scene> {
        if !self.animated() {
            return self.scene.clone();
        }

        let playback = Playback {
            time,
            prewarm: Self::PREWARM,
            ..Default::default()
        };
        let resolved = match playback.resolve(&self.document) {
            Ok(resolved) => resolved,
            Err(error) => {
                log::error!("particle playback failed: {error:#}");
                return self.scene.clone();
            }
        };

        let mut scene = (*self.scene).clone();
        resolved.apply_history(&self.document, &mut scene);
        Arc::new(scene)
    }
}

struct Cached {
    scene: CachedScene,
    version: DomVersion,
    built: Instant,
}

#[derive(Default)]
pub struct SceneCache {
    cached: Option<Cached>,
}

impl SceneCache {
    const REBUILD_INTERVAL: Duration = Duration::from_millis(50);

    pub fn get(&mut self, place: &Place, ctx: &egui::Context) -> &CachedScene {
        let version = place.dom_version();
        let rebuild = match &self.cached {
            None => true,
            Some(cached) if cached.version == version => false,
            Some(cached) => {
                let elapsed = cached.built.elapsed();
                if elapsed < Self::REBUILD_INTERVAL {
                    ctx.request_repaint_after(Self::REBUILD_INTERVAL - elapsed);
                }
                elapsed >= Self::REBUILD_INTERVAL
            }
        };

        if rebuild {
            let started = Instant::now();
            let dom = place.to_weak_dom();
            let copied = started.elapsed();
            let scene = CachedScene::from_dom(dom);

            log::info!("copy {copied:?}, extract {:?}", started.elapsed() - copied);

            self.cached = Some(Cached {
                scene,
                version,
                built: Instant::now(),
            });
        }

        &self.cached.as_ref().expect("built above").scene
    }
}
