//! The compositor behind the signature moments (native bar section 4.2):
//! every effect slot the views lay down (`components::effects`) becomes one
//! rune-fx layer, painted where the slot sits in Rune's painter stream. The
//! slot's mark says which effect and its data carries the effect's few
//! numbers. The views lay slots only while the environment allows effects
//! (never on the CPU renderer), so with none on screen this draws the UI as
//! Rune would and asks for no extra frames.

use rune::compose::{Compositor, DeviceKey, Frame};
use rune::render::{EffectPhase, EffectSite, KIND_EFFECT};
use rune_fx::{
    AuroraParams, Fx, FxFrame, FxLayer, FxOptions, FxRenderer, FxSlot, GlowParams, GlowStyle,
    Shape, ShimmerParams, rgb,
};
use systemprompt_ui_views::components::effects::{AURORA, AURORA_PACE, GLOW, SHIMMER};

// Why: a packed colour back to its 24-bit sRGB integer.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "packed from 24 bits"
)]
const fn hex(packed: f32) -> u32 {
    packed.max(0.0) as u32 & 0x00ff_ffff
}

fn layer(mark: u32, d: [f32; 4], shape: Shape, t: f32) -> Option<FxLayer> {
    let fx = match mark {
        SHIMMER => Fx::shimmer(ShimmerParams {
            color: rgb(hex(d[0])),
            intensity: d[1],
            period: d[2],
            band: d[3],
            ..ShimmerParams::default()
        }),
        AURORA => Fx::aurora(AuroraParams {
            a: rgb(hex(d[0])),
            b: rgb(hex(d[1])),
            c: rgb(hex(d[2])),
            intensity: d[3],
            speed: AURORA_PACE,
            ..AuroraParams::default()
        }),
        GLOW => Fx::glow(GlowParams {
            style: GlowStyle::Soft,
            color: rgb(hex(d[0])),
            intensity: d[1],
            radius: d[2],
            ..GlowParams::default()
        }),
        _ => return None,
    };
    Some(fx.on(shape).at(t))
}

struct Cache {
    device_key: DeviceKey,
    format: wgpu::TextureFormat,
    fx: FxRenderer,
}

/// The host's compositor; install it with `App::compositor`.
#[derive(Default)]
pub(super) struct Effects {
    cache: Option<Cache>,
    live: bool,
}

impl<S: 'static> Compositor<S> for Effects {
    // Why: only while a slot is on screen does an effect move; with none,
    // the window draws on Rune's own schedule.
    fn animating(&self) -> bool {
        self.live
    }

    fn release_gpu(&mut self) {
        self.cache = None;
    }

    #[expect(
        clippy::many_single_char_names,
        clippy::tuple_array_conversions,
        reason = "a rectangle reads as x, y, w and h; Rune takes the viewport as an array"
    )]
    fn render(&mut self, f: &mut Frame<'_, S>) {
        let (device, queue, size) = (f.device, f.queue, f.size);
        #[expect(clippy::cast_possible_truncation, reason = "a clock in seconds")]
        let t = f.rt.t as f32;
        let mut at: Vec<u32> = Vec::new();
        let mut layers: Vec<FxLayer> = Vec::new();
        let mut placements: Vec<FxSlot> = Vec::new();
        for (n, i) in f.rt.instances.iter().enumerate() {
            if i.params[1] != KIND_EFFECT {
                continue;
            }
            let mark = f.rt.marks.get(n).copied().unwrap_or(0);
            let k = i.params[3];
            let [x, y, w, h] = i.rect.map(|v| v / k);
            let r = i.radii.iter().fold(0.0f32, |a, v| a.max(v.abs())) / k;
            let Some(l) = layer(mark, i.uv, Shape::rounded(x, y, w, h, r), t) else {
                continue;
            };
            #[expect(clippy::cast_possible_truncation, reason = "an instance index")]
            at.push(n as u32);
            layers.push(l);
            placements.push(FxSlot::default().scale(k).clip(i.clip, i.fade));
        }
        self.live = !layers.is_empty();
        let device_key = f.device_key();
        if self
            .cache
            .as_ref()
            .is_none_or(|c| c.device_key != device_key || c.format != f.format)
        {
            let mut fx = FxRenderer::new(device, f.format, FxOptions { dither: true });
            // Why: a slot inside a fading (isolated) layer, as the arrival
            // glow is while its dialog fades in, draws into Rune's
            // half-float layer target rather than the window's.
            fx.add_format(device, wgpu::TextureFormat::Rgba16Float);
            self.cache = Some(Cache {
                device_key,
                format: f.format,
                fx,
            });
        }
        let Some(cache) = self.cache.as_mut() else {
            return;
        };
        let fx = &mut cache.fx;
        fx.set_srgb_blend(f.srgb_blend());
        fx.prepare_with_encoder(
            device,
            queue,
            f.encoder,
            &FxFrame {
                viewport: [size.0, size.1],
                scale: 1.0,
                layers: &layers,
                backdrop: None,
                sources: &[],
            },
            &placements,
        );
        let clear = f.rt.clear_color();
        f.ui.prepare(device, queue, &mut f.rt.text.atlas, &f.rt.instances, size);
        f.ui.draw_with_backdrop(
            f.encoder,
            f.target,
            clear,
            &mut |phase, s: &EffectSite<'_>| {
                let Some(k) = at.iter().position(|n| *n == s.index) else {
                    return;
                };
                if let EffectPhase::Draw(pass) = phase {
                    fx.draw_layer_in(pass, s.format, s.origin, k);
                }
            },
        );
    }
}
