use super::*;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Outfit {
    pub look: atelier::Look,
    pub motion: f32,
}
#[derive(Default)]
pub struct WardrobeLayer(Mutex<HashMap<u32, Outfit>>);
impl WardrobeLayer {
    pub fn clear(&self) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clear()
    }
    pub fn update(&self, id: u32, outfit: Option<Outfit>) {
        let mut current = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(o) = outfit {
            current.insert(id, o);
        } else {
            current.remove(&id);
        }
    }
    fn get(&self, id: u32) -> Option<Outfit> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&id)
            .copied()
    }
    pub fn install(self: &Arc<Self>, layers: &mut dyn EntityLayers) {
        for model in layers.player_models() {
            let target = LayerTarget::Player(model);
            if layers
                .add(
                    target.clone(),
                    Arc::new(PlayerLayer(
                        self.clone(),
                        matches!(model, PlayerModel::Slim),
                    )),
                )
                .is_err()
            {
                continue;
            }
            // Keep vanilla's equipment checks for players without a replacement.
            if layers.stock_layers(&target).contains(&StockLayer::Wings) {
                let stock = Arc::new(Elytra(self.clone()));
                if layers.add_with_stock(target.clone(), stock).is_ok() {
                    let _ = layers.hide(target, StockLayer::Wings);
                }
            }
        }
    }
}
struct Elytra(Arc<WardrobeLayer>);
impl StockEntityRenderLayer for Elytra {
    fn submit(
        &self,
        e: &EntityRenderState,
        parts: Option<&PosedParts>,
        _: &mut dyn BlockEntityDrawContext,
        stock: &mut dyn StockLayerDraw,
    ) -> Result<(), String> {
        if !self.0.get(e.id).is_some_and(|o| {
            atelier::GROUPS14[1].1.contains(&o.look.back)
                && visible(parts, HumanoidPart::Body).is_some()
        }) {
            let _ = stock.draw_stock_layer(StockLayer::Wings);
        }
        Ok(())
    }
}
fn visible(parts: Option<&PosedParts>, part: HumanoidPart) -> Option<PartPose> {
    parts?.get(part).filter(|v| v.visible).map(|v| v.pose)
}
fn attach(draw: &mut dyn BlockEntityDrawContext, p: PartPose) {
    draw.translate([p.x / 16., p.y / 16., p.z / 16.]);
    for (axis, rad) in [
        ([0., 0., 1.], p.z_rot),
        ([0., 1., 0.], p.y_rot),
        ([1., 0., 0.], p.x_rot),
    ] {
        if rad != 0. {
            draw.rotate_about(axis, rad.to_degrees(), [0.; 3]);
        }
    }
    // Atelier measures from feet, +Y up, +Z forward. ModelPart measures from
    // neck, +Y down, -Z forward. Root scale and flight tilt are already applied.
    draw.scale([p.x_scale, -p.y_scale, -p.z_scale]);
    draw.translate([0., -24. / 16., 0.]);
}
fn geometry(
    draw: &mut dyn BlockEntityDrawContext,
    look: atelier::Look,
    t: f32,
    motion: f32,
    slim: bool,
) {
    let face = Some(CubeFace::new("block/white_wool").with_uv([0., 0., 16., 16.]));
    for v in atelier::fitted(look, t, false, None, motion, slim) {
        if let Some(points) = v.face {
            let mut q = points.map(|p| p.map(|n| n / 16.));
            draw.quad("block/white_wool", q, [0., 0., 16., 16.], v.color);
            if look.back == 4 {
                q.reverse();
                draw.quad("block/white_wool", q, [0., 0., 16., 16.], v.color);
            }
        } else {
            let lo = std::array::from_fn(|k| v.pos[k] - v.dim[k] * 0.5);
            let hi = std::array::from_fn(|k| v.pos[k] + v.dim[k] * 0.5);
            draw.cube(lo, hi, [face; 6], v.color);
        }
    }
}
struct PlayerLayer(Arc<WardrobeLayer>, bool);
impl EntityRenderLayer for PlayerLayer {
    fn submit(
        &self,
        e: &EntityRenderState,
        parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(Outfit { look, motion }) = self.0.get(e.id) else {
            return Ok(());
        };
        let t = e.age * 0.16;
        // Floating companions and particles stay upright, even during a barrel roll.
        if look.buddy != 0 || look.effect != 0 {
            geometry(
                draw,
                atelier::Look {
                    head: 0,
                    back: 0,
                    pet: false,
                    ..look
                },
                t,
                motion,
                self.1,
            );
        }
        if parts.is_none() || !draw.model_frame() {
            return Ok(());
        }
        let base = atelier::Look {
            effect: 0,
            buddy: 0,
            ..look
        };
        for (part, items) in [
            (HumanoidPart::Body, atelier::Look { head: 0, ..base }),
            (
                HumanoidPart::Head,
                atelier::Look {
                    back: 0,
                    pet: false,
                    ..base
                },
            ),
        ] {
            if items.head == 0 && items.back == 0 && !items.pet {
                continue;
            }
            if let Some(p) = visible(parts, part) {
                draw.push();
                attach(draw, p);
                geometry(draw, items, t, motion, self.1);
                draw.pop();
            }
        }
        Ok(())
    }
}

pub fn spread(ticks: i32, partial: f32, walk: f32) -> f32 {
    let base = walk.clamp(0., 1.) * 0.32;
    if ticks <= 0 {
        return base;
    }
    let u = ((ticks as f32 + partial) / 10.).clamp(0., 1.);
    base + (1. - base) * u * u
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Capture(Vec<([f32; 3], f32)>);
    impl BlockEntityDrawContext for Capture {
        fn translate(&mut self, by: [f32; 3]) {
            self.0.push((by, 0.))
        }
        fn rotate_about(&mut self, axis: [f32; 3], degrees: f32, pivot: [f32; 3]) {
            assert_eq!(pivot, [0.; 3]);
            self.0.push((axis, degrees))
        }
        fn scale(&mut self, by: [f32; 3]) {
            self.0.push((by, 0.))
        }
    }
    #[test]
    fn head_and_body_follow_separate_pivots() {
        let mut d = Capture::default();
        let p = PartPose::offset_and_rotation(0., 4., 1., 0.5, -0.25, 0.75);
        attach(&mut d, p);
        assert_eq!(
            d.0,
            vec![
                ([0., 0.25, 0.0625], 0.),
                ([0., 0., 1.], 0.75f32.to_degrees()),
                ([0., 1., 0.], -0.25f32.to_degrees()),
                ([1., 0., 0.], 0.5f32.to_degrees()),
                ([1., -1., -1.], 0.),
                ([0., -1.5, 0.], 0.)
            ]
        );
        let mut d = Capture::default();
        attach(&mut d, PartPose::ZERO);
        assert_eq!(d.0.len(), 3);
        assert_eq!(d.0[0].0, [0.; 3]);
    }
    #[test]
    fn takeoff_opens_wings_without_treating_a_jump_as_flight() {
        assert_eq!(spread(0, 0.8, 0.), 0.);
        assert_eq!(spread(4, 1., 0.), 0.25);
        assert_eq!(spread(10, 0., 0.), 1.);
        assert_eq!(spread(100, 0., 1.), 1.);
    }
    #[test]
    fn outfits_do_not_leak_between_players_or_frames() {
        let layer = WardrobeLayer::default();
        layer.update(
            12,
            Some(Outfit {
                look: atelier::Look {
                    back: 1,
                    ..Default::default()
                },
                motion: 0.,
            }),
        );
        assert!(layer.get(22).is_none());
        assert_eq!(layer.get(12).unwrap().look.back, 1);
        layer.clear();
        assert!(layer.get(12).is_none());
    }
}
