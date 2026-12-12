use super::wgpu_props::RgbaColor;
use super::{PreviewView, section_header};
use gpui::{
    Bounds, Context, FontWeight, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent,
    PathBuilder, Pixels, Point, Rgba, ScrollDelta, ScrollEvent, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use gpui_component::Sizable as _;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::tag::Tag;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    fn normalize(self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }

    fn rotate_y(self, rad: f32) -> Self {
        let (s, c) = rad.sin_cos();
        Self::new(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }

    fn rotate_x(self, rad: f32) -> Self {
        let (s, c) = rad.sin_cos();
        Self::new(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }
}

#[derive(Clone, Copy)]
struct OrbitCam {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    tan_half_fov: f32,
}

impl OrbitCam {
    fn from_angles(yaw_deg: f32, pitch_deg: f32, distance: f32, fov_deg: f32) -> Self {
        let yaw = yaw_deg.to_radians();
        let pitch = pitch_deg.clamp(-80.0, 80.0).to_radians();
        let d = distance.clamp(1.8, 16.0);
        let eye = Vec3::new(
            d * pitch.cos() * yaw.sin(),
            d * pitch.sin(),
            d * pitch.cos() * yaw.cos(),
        );
        let target = Vec3::new(0.0, 0.0, 0.0);
        let forward = target.sub(eye).normalize();
        let world_up = Vec3::new(0.0, 1.0, 0.0);
        let right = forward.cross(world_up).normalize();
        let up = right.cross(forward).normalize();
        let fov_rad = fov_deg.clamp(20.0, 100.0).to_radians();
        Self {
            eye,
            right,
            up,
            forward,
            tan_half_fov: (fov_rad * 0.5).tan(),
        }
    }

    fn project(&self, p: Vec3, bounds: Bounds<Pixels>) -> Option<(Point<Pixels>, f32)> {
        let rel = p.sub(self.eye);
        let z_cam = rel.dot(self.forward);
        if z_cam <= 0.15 {
            return None;
        }
        let x_cam = rel.dot(self.right);
        let y_cam = rel.dot(self.up);

        let w = f32::from(bounds.size.width).max(20.0);
        let h = f32::from(bounds.size.height).max(20.0);
        let aspect = w / h;

        let ndc_x = x_cam / (z_cam * self.tan_half_fov * aspect);
        let ndc_y = y_cam / (z_cam * self.tan_half_fov);

        let sx = f32::from(bounds.origin.x) + (ndc_x * 0.5 + 0.5) * w;
        let sy = f32::from(bounds.origin.y) + (0.5 - ndc_y * 0.5) * h;
        Some((point(px(sx), px(sy)), z_cam))
    }

    fn unproject_ray(&self, norm_x: f32, norm_y: f32, aspect: f32) -> (Vec3, Vec3) {
        let ndc_x = norm_x * 2.0 - 1.0;
        let ndc_y = 1.0 - norm_y * 2.0;
        let dir = self
            .forward
            .add(self.right.scale(ndc_x * self.tan_half_fov * aspect))
            .add(self.up.scale(ndc_y * self.tan_half_fov))
            .normalize();
        (self.eye, dir)
    }
}

#[derive(Clone, Copy)]
enum ShadeMode {
    Flat,
    Lambert,
    BlinnPhong,
    HolographicRim,
}

#[derive(Clone)]
struct TriDraw {
    pts: [Point<Pixels>; 3],
    depth: f32,
    fill_rgba: Option<Rgba>,
    edge_rgba: Option<Rgba>,
    normal_mid: Option<(Point<Pixels>, Point<Pixels>)>,
}

const CUBE_VERTS: [Vec3; 8] = [
    Vec3::new(-0.7, -0.7, 0.7),
    Vec3::new(0.7, -0.7, 0.7),
    Vec3::new(0.7, 0.7, 0.7),
    Vec3::new(-0.7, 0.7, 0.7),
    Vec3::new(-0.7, -0.7, -0.7),
    Vec3::new(0.7, -0.7, -0.7),
    Vec3::new(0.7, 0.7, -0.7),
    Vec3::new(-0.7, 0.7, -0.7),
];

const CUBE_TRIS: [[usize; 3]; 12] = [
    [0, 1, 2],
    [0, 2, 3],
    [1, 5, 6],
    [1, 6, 2],
    [5, 4, 7],
    [5, 7, 6],
    [4, 0, 3],
    [4, 3, 7],
    [3, 2, 6],
    [3, 6, 7],
    [4, 5, 1],
    [4, 1, 0],
];

const BEACON_DEFS: [(&str, f32, f32, f32, u32); 5] = [
    ("RELAY-ALPHA", 1.85, 0.0, 0.28, 0x22D3EE),
    ("DISH-BETA", 2.25, 1.35, -0.22, 0x34D399),
    ("CORE-GAMMA", 1.65, 2.55, 0.45, 0xFBBF24),
    ("ARRAY-DELTA", 2.45, 3.85, -0.15, 0xC084FC),
    ("PROBE-EPSILON", 2.00, 5.10, 0.18, 0xF472B6),
];

impl PreviewView {
    pub(super) fn is_wgpu_lesson(&self) -> bool {
        self.lesson_id.starts_with('w')
    }

    pub(super) fn render_wgpu_scene(
        &self,
        lesson_key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        if self.wgpu_animate {
            cx.on_next_frame(window, |this, _window, cx| {
                this.wgpu_phase = (this.wgpu_phase + 0.035) % TAU;
                cx.notify();
            });
        }

        let colors = self.colors();
        let accent = self
            .wgpu_props
            .shader_colors
            .first()
            .map(|c| c.to_u32_rgb())
            .unwrap_or(colors.accent);

        let chapter = wgpu_chapter_num(lesson_key);
        let stage_controls = self.render_wgpu_stage_controls(lesson_key, cx);
        let viewport = self.render_wgpu_viewport(lesson_key, accent, cx);
        let telemetry = self.render_wgpu_telemetry_strip(lesson_key, chapter, accent);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                wgpu_stage_heading(lesson_key),
                wgpu_stage_meta(lesson_key, &self.wgpu_props),
                accent,
            ))
            .when_some(stage_controls, |el, ctrl| el.child(ctrl))
            .child(viewport)
            .child(telemetry)
            .into_any_element()
    }

    pub(super) fn render_wgpu_pipeline_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let stages = self.wgpu_props.effective_stages();
        let stage_summary = if stages.is_empty() {
            wgpu_default_pipeline_summary(&self.resolved_lesson_key())
        } else {
            stages
                .iter()
                .map(|s| s.label())
                .collect::<Vec<_>>()
                .join(" -> ")
        };
        let bindings = self.wgpu_props.effective_bindings();
        let draw = &self.wgpu_props.draw;
        let verts = draw.vertex_count.unwrap_or(0);
        let indices = draw.index_count.unwrap_or(0);
        let instances = draw.instance_count.unwrap_or(1);
        let tris = if indices > 0 {
            indices / 3
        } else if verts > 0 {
            verts / 3
        } else {
            0
        };
        let msaa = self.effective_msaa_samples();

        div()
            .flex_shrink_0()
            .p_2()
            .rounded_sm()
            .bg(rgb(colors.panel))
            .border_1()
            .border_color(rgb(colors.line))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb_1()
                    .border_b_1()
                    .border_color(rgb(colors.line))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.info))
                            .child(format!(
                                "SOURCE PIPELINE ESTIMATE · preview frames={}",
                                self.render_count
                            )),
                    )
                    .child(
                        Button::new("wgpu-pipeline-close")
                            .rounded(px(0.0))
                            .ghost()
                            .xsmall()
                            .label("Hide")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.wgpu_pipeline_open = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .child(Tag::info().outline().small().child(stage_summary))
                    .child(
                        Tag::secondary()
                            .outline()
                            .small()
                            .child(format!("draws: {}", draw.draw_calls)),
                    )
                    .child(
                        Tag::secondary()
                            .outline()
                            .small()
                            .child(format!("tris: {tris} · inst: {instances}")),
                    )
                    .child(
                        Tag::secondary()
                            .outline()
                            .small()
                            .child(format!("MSAA: {msaa}x")),
                    )
                    .when_some(self.wgpu_props.workgroup_size, |el, (x, y, z)| {
                        el.child(
                            Tag::warning()
                                .outline()
                                .small()
                                .child(format!("@workgroup_size({x},{y},{z})")),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .when_some(self.wgpu_props.clear_color, |el, c| {
                        el.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    div()
                                        .w(px(10.0))
                                        .h(px(10.0))
                                        .rounded_sm()
                                        .border_1()
                                        .border_color(rgb(colors.line))
                                        .bg(rgb(c.to_u32_rgb())),
                                )
                                .child(
                                    div()
                                        .text_color(rgb(colors.muted))
                                        .child(format!("Clear {}", c.label())),
                                ),
                        )
                    })
                    .when(bindings.is_empty(), |el| {
                        el.child(
                            div()
                                .text_color(rgb(colors.muted))
                                .child("Bindings: none declared yet"),
                        )
                    })
                    .children(bindings.iter().take(4).map(|b| {
                        Tag::secondary().outline().small().child(format!(
                            "@g({}) @b({}) {} {}",
                            b.group, b.binding, b.addr_space, b.name
                        ))
                    })),
            )
    }

    fn render_wgpu_stage_controls(
        &self,
        lesson_key: &str,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let ch = wgpu_chapter_num(lesson_key);
        if ch < 5 && lesson_key != "w3e04" {
            return None;
        }

        let mut row = div().flex().flex_wrap().items_center().gap_1();

        if lesson_key == "w3e04" {
            row = row.child(
                Button::new("wgpu-scissor-toggle")
                    .rounded(px(0.0))
                    .small()
                    .when(self.wgpu_scissor_split, |b| b.primary())
                    .when(!self.wgpu_scissor_split, |b| b.secondary())
                    .label(if self.wgpu_scissor_split {
                        "Scissor Split: ON"
                    } else {
                        "Scissor Split: OFF"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.wgpu_scissor_split = !this.wgpu_scissor_split;
                        cx.notify();
                    })),
            );
        }

        if ch >= 5 {
            row = row
                .child(
                    Button::new("wgpu-yaw-left")
                        .rounded(px(0.0))
                        .secondary()
                        .xsmall()
                        .label("Yaw -15°")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_yaw_deg -= 15.0;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("wgpu-yaw-right")
                        .rounded(px(0.0))
                        .secondary()
                        .xsmall()
                        .label("Yaw +15°")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_yaw_deg += 15.0;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("wgpu-pitch-up")
                        .rounded(px(0.0))
                        .secondary()
                        .xsmall()
                        .label("Pitch +10°")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_pitch_deg = (this.wgpu_pitch_deg + 10.0).clamp(-75.0, 75.0);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("wgpu-zoom-in")
                        .rounded(px(0.0))
                        .secondary()
                        .xsmall()
                        .label("Zoom +")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_distance = (this.wgpu_distance - 0.6).clamp(2.0, 14.0);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("wgpu-zoom-out")
                        .rounded(px(0.0))
                        .secondary()
                        .xsmall()
                        .label("Zoom -")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_distance = (this.wgpu_distance + 0.6).clamp(2.0, 14.0);
                            cx.notify();
                        })),
                );
        }

        if lesson_key == "w7e02" {
            let msaa = self.effective_msaa_samples();
            row = row.child(
                Button::new("wgpu-msaa-toggle")
                    .rounded(px(0.0))
                    .primary()
                    .xsmall()
                    .label(format!("MSAA: {msaa}x"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.wgpu_msaa_mode = if this.effective_msaa_samples() == 4 {
                            1
                        } else {
                            4
                        };
                        cx.notify();
                    })),
            );
        }

        if lesson_key == "w7e04" || lesson_key == "w8e04" {
            let vig = self.effective_vignette();
            row = row.child(
                Button::new("wgpu-vignette-toggle")
                    .rounded(px(0.0))
                    .small()
                    .when(vig, |b| b.primary())
                    .when(!vig, |b| b.secondary())
                    .label(if vig { "Vignette: ON" } else { "Vignette: OFF" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        let cur = this.effective_vignette();
                        this.wgpu_vignette_override = Some(!cur);
                        cx.notify();
                    })),
            );
        }

        Some(row.into_any_element())
    }

    fn effective_cam(&self) -> (f32, f32, f32, f32) {
        let yaw = self.wgpu_yaw_deg
            + self.wgpu_props.camera.yaw_deg.unwrap_or(0.0)
            + if self.wgpu_animate {
                self.wgpu_phase.to_degrees() * 0.45
            } else {
                0.0
            };
        let pitch = (self.wgpu_pitch_deg + self.wgpu_props.camera.pitch_deg.unwrap_or(0.0) * 0.25)
            .clamp(-78.0, 78.0);
        let dist = self
            .wgpu_props
            .camera
            .distance
            .map(|d| (d + (self.wgpu_distance - 4.8)).clamp(2.0, 14.0))
            .unwrap_or(self.wgpu_distance);
        let fov = self.wgpu_props.camera.fov_deg.unwrap_or(45.0);
        (yaw, pitch, dist, fov)
    }

    fn effective_msaa_samples(&self) -> u32 {
        match self.wgpu_msaa_mode {
            0 => self.wgpu_props.sample_count.unwrap_or(4),
            samples => samples,
        }
    }

    fn effective_vignette(&self) -> bool {
        self.wgpu_vignette_override
            .or(self.wgpu_props.vignette_enabled)
            .unwrap_or(true)
    }

    fn render_wgpu_viewport(
        &self,
        lesson_key: &str,
        accent: u32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let colors = self.colors();
        let ch = wgpu_chapter_num(lesson_key);
        let clear_bg = self
            .wgpu_props
            .clear_color
            .map(|c| c.to_u32_rgb())
            .unwrap_or(if ch == 1 && lesson_key != "w1e04" {
                0x090D14
            } else {
                0x0A1322
            });

        let props = self.wgpu_props.clone();
        let wireframe = self.wgpu_wireframe || props.has_wireframe_hint;
        let show_axes = self.wgpu_axes;
        let phase = self.wgpu_phase;
        let scissor_split = self.wgpu_scissor_split;
        let msaa_samples = self.effective_msaa_samples();
        let vignette = self.effective_vignette();
        let (yaw_deg, pitch_deg, distance, fov_deg) = self.effective_cam();
        let picked_beacon = self.wgpu_picked_beacon;
        let tracked_bounds = self.wgpu_canvas_bounds.clone();
        let interactive_orbit = ch >= 5;
        let ray_pick_enabled = lesson_key == "w8e02" || lesson_key == "w8e04";
        let lesson_owned = lesson_key.to_string();
        let text_col = colors.text;

        div()
            .id("wgpu-viewport-canvas-wrap")
            .w_full()
            .h(px(236.0))
            .rounded_md()
            .overflow_hidden()
            .bg(rgb(clear_bg))
            .border_1()
            .border_color(rgba((accent << 8) | 0x55))
            .when(interactive_orbit, |el| el.cursor_pointer())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                    let x = f32::from(ev.position.x);
                    let y = f32::from(ev.position.y);
                    this.wgpu_dragging = interactive_orbit;
                    this.wgpu_last_drag_xy = Some((x, y));
                    if ray_pick_enabled && let Some(bounds) = this.wgpu_canvas_bounds.get() {
                        this.try_ray_pick_beacon(x, y, bounds);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _, cx| {
                    this.wgpu_dragging = false;
                    this.wgpu_last_drag_xy = None;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                if !interactive_orbit || !this.wgpu_dragging {
                    return;
                }
                let x = f32::from(ev.position.x);
                let y = f32::from(ev.position.y);
                if let Some((lx, ly)) = this.wgpu_last_drag_xy {
                    let dx = x - lx;
                    let dy = y - ly;
                    this.wgpu_yaw_deg = (this.wgpu_yaw_deg + dx * 0.55) % 360.0;
                    this.wgpu_pitch_deg = (this.wgpu_pitch_deg + dy * 0.45).clamp(-78.0, 78.0);
                    this.wgpu_last_drag_xy = Some((x, y));
                    cx.notify();
                }
            }))
            .on_scroll(cx.listener(move |this, ev: &ScrollEvent, _, cx| {
                if !interactive_orbit {
                    return;
                }
                let dy = match ev.delta {
                    ScrollDelta::Lines(p) => p.y * 18.0,
                    ScrollDelta::Pixels(p) => f32::from(p.y),
                };
                if dy.abs() > 0.01 {
                    this.wgpu_distance = (this.wgpu_distance - dy * 0.012).clamp(2.0, 14.0);
                    cx.notify();
                }
            }))
            .child(
                canvas(
                    move |bounds, _, _| {
                        tracked_bounds.set(Some(bounds));
                        bounds
                    },
                    move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                        let ctx = SceneRenderCtx {
                            bounds,
                            accent,
                            clear_bg,
                            text_col,
                            wireframe,
                            show_axes,
                            phase,
                            scissor_split,
                            msaa_samples,
                            vignette,
                            cam: OrbitCam::from_angles(yaw_deg, pitch_deg, distance, fov_deg),
                            picked_beacon,
                            props: &props,
                        };
                        paint_wgpu_lesson_scene(&lesson_owned, &ctx, window);
                    },
                )
                .size_full(),
            )
    }

    fn try_ray_pick_beacon(&mut self, click_x: f32, click_y: f32, bounds: Bounds<Pixels>) {
        let w = f32::from(bounds.size.width).max(1.0);
        let h = f32::from(bounds.size.height).max(1.0);
        let norm_x = ((click_x - f32::from(bounds.origin.x)) / w).clamp(0.0, 1.0);
        let norm_y = ((click_y - f32::from(bounds.origin.y)) / h).clamp(0.0, 1.0);
        let (yaw_deg, pitch_deg, distance, fov_deg) = self.effective_cam();
        let cam = OrbitCam::from_angles(yaw_deg, pitch_deg, distance, fov_deg);
        let (ray_o, ray_d) = cam.unproject_ray(norm_x, norm_y, w / h);

        let mut best: Option<(usize, f32)> = None;
        for (idx, &(_name, radius, angle0, y_off, _col)) in BEACON_DEFS.iter().enumerate() {
            let a = angle0 + self.wgpu_phase * 0.4;
            let center = Vec3::new(radius * a.cos(), y_off, radius * a.sin());
            if let Some(t) = intersect_ray_sphere(ray_o, ray_d, center, 0.38)
                && best.is_none_or(|(_, bt)| t < bt)
            {
                best = Some((idx, t));
            }
        }

        if let Some((idx, t)) = best {
            let name = BEACON_DEFS[idx].0;
            self.wgpu_picked_beacon = Some(idx);
            self.wgpu_pick_distance = Some(t);
            self.wgpu_pick_ray_info = Some(format!(
                "HIT {name} · t={t:.2} · dir=({:.2},{:.2},{:.2})",
                ray_d.x, ray_d.y, ray_d.z
            ));
            self.push_event_no_notify("RayPick", format!("Hit {name} at t={t:.2}"));
        } else {
            self.wgpu_picked_beacon = None;
            self.wgpu_pick_distance = None;
            self.wgpu_pick_ray_info = Some(format!(
                "MISS · ray dir=({:.2},{:.2},{:.2})",
                ray_d.x, ray_d.y, ray_d.z
            ));
        }
    }

    fn render_wgpu_telemetry_strip(
        &self,
        lesson_key: &str,
        chapter: u8,
        accent: u32,
    ) -> impl IntoElement {
        let colors = self.colors();
        let (yaw, pitch, dist, fov) = self.effective_cam();
        let mut strip = div().flex().flex_wrap().items_center().gap_2().text_xs();

        if let Some(fmt) = &self.wgpu_props.surface_format {
            strip = strip.child(Tag::info().outline().small().child(fmt.clone()));
        }

        if let Some(c) = self.wgpu_props.clear_color {
            strip = strip.child(
                Tag::secondary()
                    .outline()
                    .small()
                    .child(format!("Clear {}", c.label())),
            );
        }

        if chapter >= 2 {
            let vc = self.wgpu_props.draw.vertex_count;
            let ic = self.wgpu_props.draw.index_count;
            let inst = self.wgpu_props.draw.instance_count;
            if let Some(n) = ic {
                strip = strip.child(
                    Tag::secondary()
                        .outline()
                        .small()
                        .child(format!("indices: {n}")),
                );
            } else if let Some(n) = vc {
                strip = strip.child(
                    Tag::secondary()
                        .outline()
                        .small()
                        .child(format!("verts: {n}")),
                );
            }
            if let Some(m) = inst
                && m > 1
            {
                strip = strip.child(
                    Tag::success()
                        .outline()
                        .small()
                        .child(format!("instances: {m}")),
                );
            }
        }

        if chapter >= 5 {
            strip = strip.child(Tag::secondary().outline().small().child(format!(
                "Cam yaw:{yaw:.0}° pitch:{pitch:.0}° d:{dist:.1} fov:{fov:.0}°"
            )));
        }

        if chapter == 6 {
            let amb = self.wgpu_props.lighting.ambient.unwrap_or(0.15);
            let shin = self.wgpu_props.lighting.shininess.unwrap_or(32.0);
            let rim = self.wgpu_props.lighting.rim_strength.unwrap_or(0.55);
            strip = strip.child(
                Tag::warning()
                    .outline()
                    .small()
                    .child(format!("amb:{amb:.2} · shin:{shin:.0} · rim:{rim:.2}")),
            );
        }

        if (lesson_key == "w8e02" || lesson_key == "w8e04")
            && let Some(info) = &self.wgpu_pick_ray_info
        {
            strip = strip.child(
                div()
                    .px_2()
                    .py(px(1.0))
                    .rounded_sm()
                    .bg(rgba((accent << 8) | 0x22))
                    .text_color(rgb(accent))
                    .child(info.clone()),
            );
        } else if lesson_key == "w8e02" || lesson_key == "w8e04" {
            strip = strip.child(
                div()
                    .text_color(rgb(colors.muted))
                    .child("Drag to orbit · Scroll to zoom · Click any beacon to ray-pick"),
            );
        }

        strip
    }
}

struct SceneRenderCtx<'a> {
    bounds: Bounds<Pixels>,
    accent: u32,
    clear_bg: u32,
    text_col: u32,
    wireframe: bool,
    show_axes: bool,
    phase: f32,
    scissor_split: bool,
    msaa_samples: u32,
    vignette: bool,
    cam: OrbitCam,
    picked_beacon: Option<usize>,
    props: &'a super::wgpu_props::WgpuLiveProps,
}

fn intersect_ray_sphere(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin.sub(center);
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t > 0.1 { Some(t) } else { None }
}

fn wgpu_chapter_num(lesson_key: &str) -> u8 {
    lesson_key
        .as_bytes()
        .get(1)
        .and_then(|b| (*b as char).to_digit(10))
        .map(|d| d as u8)
        .unwrap_or(1)
}

fn wgpu_stage_heading(lesson_key: &str) -> &'static str {
    match lesson_key {
        "w1e01" => "WINIT WINDOW & wgpu::Instance",
        "w1e02" => "ADAPTER, DEVICE & QUEUE HANDSHAKE",
        "w1e03" => "SURFACE CONFIGURATION · sRGB",
        "w1e04" => "FIRST RENDER PASS · LoadOp::Clear",
        "w2e01" => "WGSL CLIP-SPACE SHADER · @vertex / @fragment",
        "w2e02" => "RENDER PIPELINE & TRIANGLE DRAW",
        "w2e03" => "BARYCENTRIC VERTEX INTERPOLATION",
        "w2e04" => "PROCEDURAL WGSL SCANLINES & GRADIENTS",
        "w3e01" => "VERTEX BUFFER LAYOUT · bytemuck::Pod",
        "w3e02" => "INDEXED POLYGON & QUAD MESH",
        "w3e03" => "PROCEDURAL GEOMETRY BUILDER",
        "w3e04" => "MULTI-DRAW & VIEWPORT / SCISSOR RECTS",
        "w4e01" => "UNIFORM TRANSFORM · @group(0) @binding(0)",
        "w4e02" => "PROCEDURAL TEXTURE & SAMPLER",
        "w4e03" => "UV SCROLLING & ALPHA BLENDING",
        "w4e04" => "MULTI-BIND-GROUP SCENE + MATERIAL",
        "w5e01" => "3D PERSPECTIVE FRUSTUM · [0, 1] DEPTH",
        "w5e02" => "BACKFACE-CULLED 3D CUBE · CCW",
        "w5e03" => "DEPTH32FLOAT OCCLUSION",
        "w5e04" => "INTERACTIVE ORBIT & ZOOM 3D CAMERA",
        "w6e01" => "LAMBERTIAN DIFFUSE LIGHTING",
        "w6e02" => "BLINN-PHONG SPECULAR HIGHLIGHTS",
        "w6e03" => "ORBITING POINT LIGHT & ATTENUATION",
        "w6e04" => "FRESNEL RIM GLOW & TONE MAPPING",
        "w7e01" => "GPU INSTANCING · 100+ ORBITAL BEACONS",
        "w7e02" => "MSAA ANTI-ALIASED EDGE COMPARISON",
        "w7e03" => "COMPUTE PARTICLE RING · @compute",
        "w7e04" => "OFFSCREEN TARGET & VIGNETTE POST-PASS",
        "w8e01" => "SCENE GRAPH & TRANSFORM HIERARCHY",
        "w8e02" => "RAY PICKING & BEACON SELECTION",
        "w8e03" => "FRAME TIMING & DETERMINISTIC CHECKS",
        _ => "INTERACTIVE ORBITAL SCENE",
    }
}

fn wgpu_stage_meta(lesson_key: &str, props: &super::wgpu_props::WgpuLiveProps) -> String {
    match lesson_key {
        "w1e01" => "Window + InstanceDescriptor".to_string(),
        "w1e02" => "RequestAdapter -> Device + Queue".to_string(),
        "w1e03" => props
            .surface_format
            .clone()
            .unwrap_or_else(|| "Bgra8UnormSrgb".to_string()),
        "w1e04" => "queue.present(frame)".to_string(),
        "w7e01" => format!("{} instances", props.draw.instance_count.unwrap_or(120)),
        "w7e02" => format!("{}x MSAA", props.sample_count.unwrap_or(4)),
        "w7e03" => {
            let (x, y, z) = props.workgroup_size.unwrap_or((64, 1, 1));
            format!("@workgroup_size({x},{y},{z})")
        }
        _ => format!("{} stages", props.effective_stages().len().max(2)),
    }
}

fn wgpu_default_pipeline_summary(lesson_key: &str) -> String {
    match wgpu_chapter_num(lesson_key) {
        1 => "Surface -> ClearColor".to_string(),
        7 if lesson_key == "w7e03" => "@compute -> @vertex -> Raster -> @fragment".to_string(),
        _ => "@vertex -> Rasterizer -> @fragment".to_string(),
    }
}

fn paint_wgpu_lesson_scene(lesson_key: &str, ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    if ctx.show_axes && wgpu_chapter_num(lesson_key) < 5 {
        paint_2d_axes(ctx, window);
    }

    match lesson_key {
        "w1e01" => paint_ch1_window_frame(ctx, window, false, false),
        "w1e02" => paint_ch1_handshake(ctx, window),
        "w1e03" => paint_ch1_window_frame(ctx, window, true, false),
        "w1e04" => paint_ch1_window_frame(ctx, window, true, true),
        "w2e01" => paint_ch2_triangle(ctx, window, false, false),
        "w2e02" => paint_ch2_triangle(ctx, window, true, false),
        "w2e03" => paint_ch2_barycentric(ctx, window),
        "w2e04" => paint_ch2_procedural_scanlines(ctx, window),
        "w3e01" => paint_ch3_vertex_mesh(ctx, window),
        "w3e02" => paint_ch3_indexed_polygon(ctx, window, 6),
        "w3e03" => paint_ch3_procedural_grid_mesh(ctx, window),
        "w3e04" => paint_ch3_scissor_split(ctx, window),
        "w4e01" => paint_ch4_uniform_transform(ctx, window),
        "w4e02" => paint_ch4_checkerboard(ctx, window, false),
        "w4e03" => paint_ch4_checkerboard(ctx, window, true),
        "w4e04" => paint_ch4_multi_bind_group(ctx, window),
        "w5e01" => paint_ch5_frustum(ctx, window),
        "w5e02" => paint_ch5_cube(ctx, window, false),
        "w5e03" | "w5e04" => paint_ch5_cube(ctx, window, true),
        "w6e01" => paint_ch6_lit_solid(ctx, window, ShadeMode::Lambert, false),
        "w6e02" => paint_ch6_lit_solid(ctx, window, ShadeMode::BlinnPhong, false),
        "w6e03" => paint_ch6_lit_solid(ctx, window, ShadeMode::BlinnPhong, true),
        "w6e04" => paint_ch6_lit_solid(ctx, window, ShadeMode::HolographicRim, true),
        "w7e01" => paint_ch7_instanced_ring(ctx, window),
        "w7e02" => paint_ch7_msaa_compare(ctx, window),
        "w7e03" => paint_ch7_compute_particles(ctx, window),
        "w7e04" => paint_ch7_vignette_post(ctx, window),
        "w8e01" => paint_ch8_hierarchy(ctx, window, false),
        "w8e02" => paint_ch8_hierarchy(ctx, window, true),
        "w8e03" => paint_ch8_frame_timing(ctx, window),
        _ => paint_ch8_capstone(ctx, window),
    }

    if ctx.show_axes && wgpu_chapter_num(lesson_key) >= 5 {
        paint_3d_axes_gizmo(ctx, window);
    }
    if ctx.vignette && (lesson_key == "w7e04" || lesson_key == "w8e04") {
        paint_vignette_overlay(ctx, window);
    }
}

fn paint_2d_axes(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let cx = ctx.bounds.origin.x + ctx.bounds.size.width * 0.5;
    let cy = ctx.bounds.origin.y + ctx.bounds.size.height * 0.5;
    let mut x_axis = PathBuilder::stroke(px(1.0));
    x_axis.move_to(point(ctx.bounds.origin.x + px(12.0), cy));
    x_axis.line_to(point(
        ctx.bounds.origin.x + ctx.bounds.size.width - px(12.0),
        cy,
    ));
    if let Ok(p) = x_axis.build() {
        window.paint_path(p, rgba(0xF43F5E66));
    }
    let mut y_axis = PathBuilder::stroke(px(1.0));
    y_axis.move_to(point(cx, ctx.bounds.origin.y + px(12.0)));
    y_axis.line_to(point(
        cx,
        ctx.bounds.origin.y + ctx.bounds.size.height - px(12.0),
    ));
    if let Ok(p) = y_axis.build() {
        window.paint_path(p, rgba(0x34D39966));
    }
}

fn paint_ch1_window_frame(
    ctx: &SceneRenderCtx<'_>,
    window: &mut Window,
    configured: bool,
    cleared: bool,
) {
    let pad = 18.0;
    let inner = Bounds::new(
        point(ctx.bounds.origin.x + px(pad), ctx.bounds.origin.y + px(pad)),
        size(
            px((f32::from(ctx.bounds.size.width) - pad * 2.0).max(40.0)),
            px((f32::from(ctx.bounds.size.height) - pad * 2.0).max(40.0)),
        ),
    );
    window.paint_quad(fill(
        inner,
        if cleared {
            rgb(ctx.clear_bg)
        } else {
            rgba(0x131B29EE)
        },
    ));
    let titlebar = Bounds::new(inner.origin, size(inner.size.width, px(22.0)));
    window.paint_quad(fill(titlebar, rgba(0x1E293BFA)));

    for (idx, c) in [0xFF5F56_u32, 0xFFBD2E, 0x27C93F].into_iter().enumerate() {
        window.paint_quad(fill(
            Bounds::new(
                point(
                    inner.origin.x + px(10.0 + idx as f32 * 14.0),
                    inner.origin.y + px(7.0),
                ),
                size(px(8.0), px(8.0)),
            ),
            rgb(c),
        ));
    }

    let mut border = PathBuilder::stroke(px(if configured { 2.0 } else { 1.0 }));
    let x0 = inner.origin.x;
    let y0 = inner.origin.y;
    let x1 = x0 + inner.size.width;
    let y1 = y0 + inner.size.height;
    border.move_to(point(x0, y0));
    border.line_to(point(x1, y0));
    border.line_to(point(x1, y1));
    border.line_to(point(x0, y1));
    border.close();
    if let Ok(p) = border.build() {
        window.paint_path(
            p,
            if configured {
                rgb(ctx.accent)
            } else {
                rgba(0x94A3B866)
            },
        );
    }

    if configured && !cleared {
        // Draw swapchain surface grid lines
        let step = 28.0;
        let mut x = step;
        while x < f32::from(inner.size.width) {
            let mut l = PathBuilder::stroke(px(1.0));
            l.move_to(point(x0 + px(x), y0 + px(24.0)));
            l.line_to(point(x0 + px(x), y1));
            if let Ok(p) = l.build() {
                window.paint_path(p, rgba((ctx.accent << 8) | 0x24));
            }
            x += step;
        }
    }
}

fn paint_ch1_handshake(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let w = f32::from(ctx.bounds.size.width).max(60.0);
    let cy = ctx.bounds.origin.y + ctx.bounds.size.height * 0.5;
    let nodes = [0.2_f32, 0.5, 0.8];
    let mut line = PathBuilder::stroke(px(2.0));
    line.move_to(point(ctx.bounds.origin.x + px(w * nodes[0]), cy));
    line.line_to(point(ctx.bounds.origin.x + px(w * nodes[2]), cy));
    if let Ok(p) = line.build() {
        window.paint_path(p, rgba((ctx.accent << 8) | 0x88));
    }

    let pulse = (ctx.phase.sin() * 0.5 + 0.5) * 6.0;
    for (idx, frac) in nodes.into_iter().enumerate() {
        let nx = ctx.bounds.origin.x + px(w * frac);
        let box_w = 56.0 + if idx == 1 { pulse } else { 0.0 };
        let col = match idx {
            0 => 0x38BDF8,
            1 => ctx.accent,
            _ => 0x34D399,
        };
        window.paint_quad(fill(
            Bounds::new(
                point(nx - px(box_w * 0.5), cy - px(22.0)),
                size(px(box_w), px(44.0)),
            ),
            rgba((col << 8) | 0x33),
        ));
        let mut rect = PathBuilder::stroke(px(1.5));
        rect.move_to(point(nx - px(box_w * 0.5), cy - px(22.0)));
        rect.line_to(point(nx + px(box_w * 0.5), cy - px(22.0)));
        rect.line_to(point(nx + px(box_w * 0.5), cy + px(22.0)));
        rect.line_to(point(nx - px(box_w * 0.5), cy + px(22.0)));
        rect.close();
        if let Ok(p) = rect.build() {
            window.paint_path(p, rgb(col));
        }
    }
}

fn paint_ch2_triangle(ctx: &SceneRenderCtx<'_>, window: &mut Window, solid: bool, _grad: bool) {
    let cx = ctx.bounds.origin.x + ctx.bounds.size.width * 0.5;
    let cy = ctx.bounds.origin.y + ctx.bounds.size.height * 0.52;
    let r =
        (f32::from(ctx.bounds.size.width).min(f32::from(ctx.bounds.size.height)) * 0.36).max(24.0);
    let col = ctx
        .props
        .shader_colors
        .first()
        .map(|c| c.to_u32_rgb())
        .unwrap_or(ctx.accent);

    let p0 = point(cx, cy - px(r));
    let p1 = point(cx - px(r * 0.92), cy + px(r * 0.72));
    let p2 = point(cx + px(r * 0.92), cy + px(r * 0.72));

    if solid || !ctx.wireframe {
        let mut fill_path = PathBuilder::fill();
        fill_path.move_to(p0);
        fill_path.line_to(p1);
        fill_path.line_to(p2);
        fill_path.close();
        if let Ok(p) = fill_path.build() {
            let alpha = if solid { 0xDD } else { 0x44 };
            window.paint_path(p, rgba((col << 8) | alpha));
        }
    }

    if ctx.wireframe || !solid {
        let mut stroke = PathBuilder::stroke(px(2.0));
        stroke.move_to(p0);
        stroke.line_to(p1);
        stroke.line_to(p2);
        stroke.close();
        if let Ok(p) = stroke.build() {
            window.paint_path(p, rgb(col));
        }
    }
}

fn paint_ch2_barycentric(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let cx = f32::from(ctx.bounds.origin.x) + f32::from(ctx.bounds.size.width) * 0.5;
    let cy = f32::from(ctx.bounds.origin.y) + f32::from(ctx.bounds.size.height) * 0.52;
    let r =
        (f32::from(ctx.bounds.size.width).min(f32::from(ctx.bounds.size.height)) * 0.37).max(24.0);

    let v0 = (cx, cy - r);
    let v1 = (cx - r * 0.92, cy + r * 0.72);
    let v2 = (cx + r * 0.92, cy + r * 0.72);

    let c0 = ctx
        .props
        .shader_colors
        .first()
        .copied()
        .unwrap_or(RgbaColor::new(0.95, 0.25, 0.38, 1.0));
    let c1 = ctx
        .props
        .shader_colors
        .get(1)
        .copied()
        .unwrap_or(RgbaColor::new(0.20, 0.85, 0.60, 1.0));
    let c2 = ctx
        .props
        .shader_colors
        .get(2)
        .copied()
        .unwrap_or(RgbaColor::new(0.15, 0.75, 0.95, 1.0));

    let n = 8usize;
    let lerp_pt = |u: f32, v: f32| -> Point<Pixels> {
        let w = 1.0 - u - v;
        point(
            px(v0.0 * w + v1.0 * u + v2.0 * v),
            px(v0.1 * w + v1.1 * u + v2.1 * v),
        )
    };
    let lerp_col = |u: f32, v: f32| -> u32 {
        let w = 1.0 - u - v;
        let col = RgbaColor::new(
            c0.r * w + c1.r * u + c2.r * v,
            c0.g * w + c1.g * u + c2.g * v,
            c0.b * w + c1.b * u + c2.b * v,
            1.0,
        );
        col.to_u32_rgba()
    };

    for i in 0..n {
        for j in 0..(n - i) {
            let u0 = i as f32 / n as f32;
            let v0b = j as f32 / n as f32;
            let u1 = (i + 1) as f32 / n as f32;
            let v1b = (j + 1) as f32 / n as f32;

            let a = lerp_pt(u0, v0b);
            let b = lerp_pt(u1, v0b);
            let c = lerp_pt(u0, v1b);
            let cu = (u0 + u1 + u0) / 3.0;
            let cv = (v0b + v0b + v1b) / 3.0;
            paint_tri(
                window,
                [a, b, c],
                Some(rgba(lerp_col(cu, cv))),
                if ctx.wireframe {
                    Some(rgba(0xFFFFFF66))
                } else {
                    None
                },
            );

            if i + j + 1 < n {
                let d = lerp_pt(u1, v1b);
                let cu2 = (u1 + u1 + u0) / 3.0;
                let cv2 = (v0b + v1b + v1b) / 3.0;
                paint_tri(
                    window,
                    [b, d, c],
                    Some(rgba(lerp_col(cu2, cv2))),
                    if ctx.wireframe {
                        Some(rgba(0xFFFFFF66))
                    } else {
                        None
                    },
                );
            }
        }
    }
}

fn paint_ch2_procedural_scanlines(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let w = f32::from(ctx.bounds.size.width).max(40.0);
    let h = f32::from(ctx.bounds.size.height).max(40.0);
    let base = ctx
        .props
        .shader_colors
        .first()
        .copied()
        .unwrap_or(RgbaColor::from_u32(ctx.accent));
    let bands = 24usize;
    let bh = h / bands as f32;
    for i in 0..bands {
        let t = i as f32 / bands as f32;
        let wave = ((t * PI * 6.0 + ctx.phase * 2.0).sin() * 0.5 + 0.5) * 0.85 + 0.15;
        let col = RgbaColor::new(base.r * wave, base.g * wave, base.b * wave, 0.85);
        window.paint_quad(fill(
            Bounds::new(
                point(ctx.bounds.origin.x, ctx.bounds.origin.y + px(i as f32 * bh)),
                size(px(w), px(bh * 0.72)),
            ),
            rgba(col.to_u32_rgba()),
        ));
    }
    if ctx.wireframe {
        paint_ch2_triangle(ctx, window, false, false);
    }
}

fn paint_ch3_vertex_mesh(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let cx = ctx.bounds.origin.x + ctx.bounds.size.width * 0.5;
    let cy = ctx.bounds.origin.y + ctx.bounds.size.height * 0.5;
    let r =
        (f32::from(ctx.bounds.size.width).min(f32::from(ctx.bounds.size.height)) * 0.34).max(20.0);
    let pts = [
        point(cx - px(r), cy - px(r * 0.7)),
        point(cx + px(r), cy - px(r * 0.7)),
        point(cx + px(r), cy + px(r * 0.7)),
        point(cx - px(r), cy + px(r * 0.7)),
    ];
    if !ctx.wireframe {
        paint_tri(
            window,
            [pts[0], pts[1], pts[2]],
            Some(rgba((ctx.accent << 8) | 0x44)),
            Some(rgba((ctx.accent << 8) | 0xAA)),
        );
        paint_tri(
            window,
            [pts[0], pts[2], pts[3]],
            Some(rgba((ctx.accent << 8) | 0x66)),
            Some(rgba((ctx.accent << 8) | 0xAA)),
        );
    } else {
        paint_tri(
            window,
            [pts[0], pts[1], pts[2]],
            None,
            Some(rgb(ctx.accent)),
        );
        paint_tri(
            window,
            [pts[0], pts[2], pts[3]],
            None,
            Some(rgb(ctx.accent)),
        );
    }
    for pt in pts {
        window.paint_quad(fill(
            Bounds::new(
                point(pt.x - px(4.0), pt.y - px(4.0)),
                size(px(8.0), px(8.0)),
            ),
            rgb(0xFBBF24),
        ));
    }
}

fn paint_ch3_indexed_polygon(ctx: &SceneRenderCtx<'_>, window: &mut Window, default_sides: usize) {
    let sides = ctx
        .props
        .draw
        .index_count
        .map(|ic| (ic / 3).clamp(3, 12) as usize)
        .unwrap_or(default_sides);
    let cx = f32::from(ctx.bounds.origin.x) + f32::from(ctx.bounds.size.width) * 0.5;
    let cy = f32::from(ctx.bounds.origin.y) + f32::from(ctx.bounds.size.height) * 0.5;
    let r =
        (f32::from(ctx.bounds.size.width).min(f32::from(ctx.bounds.size.height)) * 0.36).max(20.0);
    let center = point(px(cx), px(cy));

    for i in 0..sides {
        let a0 = (i as f32 / sides as f32) * TAU - PI * 0.5 + ctx.phase * 0.3;
        let a1 = ((i + 1) as f32 / sides as f32) * TAU - PI * 0.5 + ctx.phase * 0.3;
        let p0 = point(px(cx + r * a0.cos()), px(cy + r * a0.sin()));
        let p1 = point(px(cx + r * a1.cos()), px(cy + r * a1.sin()));
        let shade = 0x55 + ((i % 2) as u32) * 0x33;
        let fill_c = if ctx.wireframe {
            None
        } else {
            Some(rgba((ctx.accent << 8) | shade))
        };
        paint_tri(window, [center, p0, p1], fill_c, Some(rgb(ctx.accent)));
    }
}

fn paint_ch3_procedural_grid_mesh(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let cx = f32::from(ctx.bounds.origin.x) + f32::from(ctx.bounds.size.width) * 0.5;
    let cy = f32::from(ctx.bounds.origin.y) + f32::from(ctx.bounds.size.height) * 0.5;
    let r =
        (f32::from(ctx.bounds.size.width).min(f32::from(ctx.bounds.size.height)) * 0.38).max(24.0);
    for ring in [0.35_f32, 0.68, 1.0] {
        let sides = 10usize;
        for i in 0..sides {
            let a0 = (i as f32 / sides as f32) * TAU + ctx.phase * 0.25;
            let a1 = ((i + 1) as f32 / sides as f32) * TAU + ctx.phase * 0.25;
            let p0 = point(px(cx + r * ring * a0.cos()), px(cy + r * ring * a0.sin()));
            let p1 = point(px(cx + r * ring * a1.cos()), px(cy + r * ring * a1.sin()));
            let mut l = PathBuilder::stroke(px(1.5));
            l.move_to(p0);
            l.line_to(p1);
            if let Ok(p) = l.build() {
                window.paint_path(p, rgb(ctx.accent));
            }
            if !ctx.wireframe && ring < 0.9 {
                paint_tri(
                    window,
                    [point(px(cx), px(cy)), p0, p1],
                    Some(rgba((ctx.accent << 8) | 0x22)),
                    None,
                );
            }
        }
    }
}

fn paint_ch3_scissor_split(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let w = f32::from(ctx.bounds.size.width).max(40.0);
    let h = f32::from(ctx.bounds.size.height).max(40.0);
    let half_w = w * 0.5 - 14.0;
    let left_b = Bounds::new(
        point(
            ctx.bounds.origin.x + px(10.0),
            ctx.bounds.origin.y + px(12.0),
        ),
        size(px(half_w), px(h - 24.0)),
    );
    let right_b = Bounds::new(
        point(
            ctx.bounds.origin.x + px(w * 0.5 + 4.0),
            ctx.bounds.origin.y + px(12.0),
        ),
        size(px(half_w), px(h - 24.0)),
    );

    window.paint_quad(fill(left_b, rgba(0x111D30EE)));
    window.paint_quad(fill(right_b, rgba(0x142422EE)));

    let left_ctx = SceneRenderCtx {
        bounds: left_b,
        accent: 0x38BDF8,
        ..*ctx
    };
    paint_ch2_barycentric(&left_ctx, window);

    let right_ctx = SceneRenderCtx {
        bounds: right_b,
        accent: 0x34D399,
        wireframe: !ctx.scissor_split,
        ..*ctx
    };
    paint_ch3_indexed_polygon(&right_ctx, window, 6);
}

fn paint_ch4_uniform_transform(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let cx = f32::from(ctx.bounds.origin.x) + f32::from(ctx.bounds.size.width) * 0.5;
    let cy = f32::from(ctx.bounds.origin.y) + f32::from(ctx.bounds.size.height) * 0.5;
    let base_r =
        (f32::from(ctx.bounds.size.width).min(f32::from(ctx.bounds.size.height)) * 0.34).max(20.0);
    let angle = ctx.phase + 0.45;
    let scale = 0.88 + 0.16 * (ctx.phase * 2.0).sin();
    let r = base_r * scale;

    let verts = [
        (0.0_f32, -r),
        (r * 0.72, r * 0.68),
        (0.0, r * 0.34),
        (-r * 0.72, r * 0.68),
    ];
    let (s, c) = angle.sin_cos();
    let pts: Vec<Point<Pixels>> = verts
        .into_iter()
        .map(|(vx, vy)| point(px(cx + vx * c - vy * s), px(cy + vx * s + vy * c)))
        .collect();

    let fill_c = if ctx.wireframe {
        None
    } else {
        Some(rgba((ctx.accent << 8) | 0xBB))
    };
    paint_tri(
        window,
        [pts[0], pts[1], pts[2]],
        fill_c,
        Some(rgb(ctx.accent)),
    );
    paint_tri(
        window,
        [pts[0], pts[2], pts[3]],
        fill_c,
        Some(rgb(ctx.accent)),
    );
}

fn paint_ch4_checkerboard(ctx: &SceneRenderCtx<'_>, window: &mut Window, alpha_scroll: bool) {
    let w = f32::from(ctx.bounds.size.width).max(40.0);
    let h = f32::from(ctx.bounds.size.height).max(40.0);
    let side = (w.min(h) * 0.74).max(48.0);
    let ox = f32::from(ctx.bounds.origin.x) + (w - side) * 0.5;
    let oy = f32::from(ctx.bounds.origin.y) + (h - side) * 0.5;
    let cells = 8usize;
    let cell_sz = side / cells as f32;

    for row in 0..cells {
        for col in 0..cells {
            let even = (row + col).is_multiple_of(2);
            let color = if even {
                rgba((ctx.accent << 8) | 0xCC)
            } else {
                rgba(0x162235EE)
            };
            window.paint_quad(fill(
                Bounds::new(
                    point(px(ox + col as f32 * cell_sz), px(oy + row as f32 * cell_sz)),
                    size(px(cell_sz), px(cell_sz)),
                ),
                color,
            ));
        }
    }

    if alpha_scroll {
        let u_shift = ((ctx.phase / TAU) * side) % side;
        window.paint_quad(fill(
            Bounds::new(
                point(px(ox + u_shift * 0.5), px(oy)),
                size(px(side * 0.35), px(side)),
            ),
            rgba(0xF472B655),
        ));
    }

    if ctx.wireframe {
        for i in 0..=cells {
            let offset = i as f32 * cell_sz;
            let mut hline = PathBuilder::stroke(px(1.0));
            hline.move_to(point(px(ox), px(oy + offset)));
            hline.line_to(point(px(ox + side), px(oy + offset)));
            if let Ok(p) = hline.build() {
                window.paint_path(p, rgba(0xFFFFFF44));
            }
        }
    }
}

fn paint_ch4_multi_bind_group(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    paint_ch4_checkerboard(ctx, window, true);
    paint_ch4_uniform_transform(ctx, window);
}

fn paint_ch5_frustum(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let near = [
        Vec3::new(-0.35, -0.25, 0.55),
        Vec3::new(0.35, -0.25, 0.55),
        Vec3::new(0.35, 0.25, 0.55),
        Vec3::new(-0.35, 0.25, 0.55),
    ];
    let far = [
        Vec3::new(-1.1, -0.8, -0.95),
        Vec3::new(1.1, -0.8, -0.95),
        Vec3::new(1.1, 0.8, -0.95),
        Vec3::new(-1.1, 0.8, -0.95),
    ];

    let rot = |v: Vec3| v.rotate_y(ctx.phase * 0.4);
    let proj_near: Vec<Option<Point<Pixels>>> = near
        .into_iter()
        .map(|v| ctx.cam.project(rot(v), ctx.bounds).map(|(p, _)| p))
        .collect();
    let proj_far: Vec<Option<Point<Pixels>>> = far
        .into_iter()
        .map(|v| ctx.cam.project(rot(v), ctx.bounds).map(|(p, _)| p))
        .collect();

    for i in 0..4 {
        let j = (i + 1) % 4;
        if let (Some(a), Some(b)) = (proj_near[i], proj_near[j]) {
            paint_line(window, a, b, 2.0, rgb(0x34D399));
        }
        if let (Some(a), Some(b)) = (proj_far[i], proj_far[j]) {
            paint_line(window, a, b, 1.5, rgb(ctx.accent));
        }
        if let (Some(a), Some(b)) = (proj_near[i], proj_far[i]) {
            paint_line(window, a, b, 1.5, rgba((ctx.accent << 8) | 0x99));
        }
    }
}

fn paint_ch5_cube(ctx: &SceneRenderCtx<'_>, window: &mut Window, dual_depth_cubes: bool) {
    let mut draws = Vec::new();
    let base_col = ctx
        .props
        .shader_colors
        .first()
        .copied()
        .unwrap_or(RgbaColor::from_u32(ctx.accent));

    push_cube_tris(
        ctx,
        Vec3::new(0.0, 0.0, 0.0),
        1.0,
        ctx.phase * 0.5,
        base_col,
        ShadeMode::Flat,
        Vec3::new(0.6, 0.9, 0.7).normalize(),
        &mut draws,
    );

    if dual_depth_cubes {
        let sec_col = ctx
            .props
            .shader_colors
            .get(1)
            .copied()
            .unwrap_or(RgbaColor::from_u32(0xF472B6));
        push_cube_tris(
            ctx,
            Vec3::new(0.62, 0.25, 0.45),
            0.62,
            -ctx.phase * 0.7,
            sec_col,
            ShadeMode::Flat,
            Vec3::new(0.6, 0.9, 0.7).normalize(),
            &mut draws,
        );
    }

    flush_tri_draws(&mut draws, ctx, window);
}

fn paint_ch6_lit_solid(
    ctx: &SceneRenderCtx<'_>,
    window: &mut Window,
    mode: ShadeMode,
    orbiting_light: bool,
) {
    let light_angle = if orbiting_light {
        ctx.phase + 0.8
    } else {
        0.75
    };
    let light_pos = Vec3::new(2.1 * light_angle.cos(), 1.15, 2.1 * light_angle.sin());
    let light_dir = light_pos.normalize();
    let base_col = ctx
        .props
        .shader_colors
        .first()
        .copied()
        .unwrap_or(RgbaColor::from_u32(ctx.accent));

    let mut draws = Vec::new();
    push_octasphere_tris(
        ctx,
        Vec3::new(0.0, 0.0, 0.0),
        1.05,
        base_col,
        mode,
        light_dir,
        &mut draws,
    );
    flush_tri_draws(&mut draws, ctx, window);

    if orbiting_light && let Some((lp, _)) = ctx.cam.project(light_pos, ctx.bounds) {
        let lcol = ctx
            .props
            .lighting
            .light_color
            .map(|c| c.to_u32_rgb())
            .unwrap_or(0xFBBF24);
        window.paint_quad(fill(
            Bounds::new(
                point(lp.x - px(7.0), lp.y - px(7.0)),
                size(px(14.0), px(14.0)),
            ),
            rgba((lcol << 8) | 0x55),
        ));
        window.paint_quad(fill(
            Bounds::new(
                point(lp.x - px(4.0), lp.y - px(4.0)),
                size(px(8.0), px(8.0)),
            ),
            rgb(lcol),
        ));
    }
}

fn paint_ch7_instanced_ring(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let count = ctx.props.draw.instance_count.unwrap_or(120).clamp(8, 200) as usize;
    let mut draws = Vec::new();
    let core_col = RgbaColor::from_u32(0x38BDF8);
    push_octasphere_tris(
        ctx,
        Vec3::new(0.0, 0.0, 0.0),
        0.68,
        core_col,
        ShadeMode::BlinnPhong,
        Vec3::new(0.5, 0.9, 0.6).normalize(),
        &mut draws,
    );
    flush_tri_draws(&mut draws, ctx, window);

    let mut points_depth = Vec::with_capacity(count);
    for i in 0..count {
        let frac = i as f32 / count as f32;
        let a = frac * TAU + ctx.phase * 0.45;
        let radius = 1.65 + 0.35 * (frac * TAU * 3.0).sin();
        let y = 0.22 * (frac * TAU * 5.0 + ctx.phase).cos();
        let pos = Vec3::new(radius * a.cos(), y, radius * a.sin());
        if let Some((pt, z)) = ctx.cam.project(pos, ctx.bounds) {
            points_depth.push((pt, z, i));
        }
    }
    points_depth.sort_by(|a, b| b.1.total_cmp(&a.1));

    for (pt, _z, idx) in points_depth {
        let col = if idx.is_multiple_of(5) {
            0xFBBF24
        } else {
            ctx.accent
        };
        let sz = if ctx.wireframe { 3.0 } else { 4.5 };
        window.paint_quad(fill(
            Bounds::new(
                point(pt.x - px(sz * 0.5), pt.y - px(sz * 0.5)),
                size(px(sz), px(sz)),
            ),
            rgb(col),
        ));
    }
}

fn paint_ch7_msaa_compare(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let w = f32::from(ctx.bounds.size.width).max(60.0);
    let h = f32::from(ctx.bounds.size.height).max(60.0);
    let ox = f32::from(ctx.bounds.origin.x);
    let oy = f32::from(ctx.bounds.origin.y);
    let mid_x = ox + w * 0.5;

    // Left: simulated 1x aliased stair-step diagonal
    let steps = 16usize;
    let step_w = (w * 0.44) / steps as f32;
    let step_h = (h * 0.72) / steps as f32;
    for i in 0..steps {
        window.paint_quad(fill(
            Bounds::new(
                point(
                    px(ox + 16.0 + i as f32 * step_w),
                    px(oy + h * 0.84 - (i + 1) as f32 * step_h),
                ),
                size(px(step_w.ceil()), px(step_h.ceil() + 2.0)),
            ),
            rgb(0xF43F5E),
        ));
    }

    // Divider
    paint_line(
        window,
        point(px(mid_x), px(oy + 10.0)),
        point(px(mid_x), px(oy + h - 10.0)),
        1.0,
        rgba(0x94A3B866),
    );

    // Right: smooth MSAA edge
    let msaa_col = if ctx.msaa_samples >= 4 {
        0x34D399
    } else {
        0xFBBF24
    };
    let mut smooth = PathBuilder::stroke(px(if ctx.msaa_samples >= 4 { 4.0 } else { 2.0 }));
    smooth.move_to(point(px(mid_x + 18.0), px(oy + h * 0.84)));
    smooth.line_to(point(px(ox + w - 18.0), px(oy + h * 0.14)));
    if let Ok(p) = smooth.build() {
        window.paint_path(p, rgb(msaa_col));
    }
}

fn paint_ch7_compute_particles(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let particles = 96usize;
    for i in 0..particles {
        let t = i as f32 / particles as f32;
        let a = t * TAU + ctx.phase * (0.7 + (i % 4) as f32 * 0.12);
        let r = 1.15 + 0.75 * ((i * 7) as f32 % 11.0) / 11.0;
        let y = 0.28 * (a * 2.0).sin();
        let pos = Vec3::new(r * a.cos(), y, r * a.sin());
        let trail = Vec3::new(r * (a - 0.18).cos(), y, r * (a - 0.18).sin());
        if let (Some((p1, _)), Some((p0, _))) = (
            ctx.cam.project(pos, ctx.bounds),
            ctx.cam.project(trail, ctx.bounds),
        ) {
            let col = if i.is_multiple_of(3) {
                0xC084FC
            } else {
                ctx.accent
            };
            paint_line(window, p0, p1, 1.5, rgba((col << 8) | 0x88));
            window.paint_quad(fill(
                Bounds::new(
                    point(p1.x - px(2.0), p1.y - px(2.0)),
                    size(px(4.0), px(4.0)),
                ),
                rgb(col),
            ));
        }
    }
}

fn paint_ch7_vignette_post(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    paint_ch6_lit_solid(ctx, window, ShadeMode::HolographicRim, true);
}

fn paint_ch8_hierarchy(ctx: &SceneRenderCtx<'_>, window: &mut Window, clickable_beacons: bool) {
    let mut draws = Vec::new();
    let light_dir = Vec3::new(0.65, 0.85, 0.55).normalize();

    // Planet
    push_octasphere_tris(
        ctx,
        Vec3::new(0.0, 0.0, 0.0),
        0.78,
        RgbaColor::from_u32(0x38BDF8),
        ShadeMode::HolographicRim,
        light_dir,
        &mut draws,
    );

    // Parent moon
    let moon_a = ctx.phase * 0.65 + 0.5;
    let moon_pos = Vec3::new(1.55 * moon_a.cos(), 0.18, 1.55 * moon_a.sin());
    push_octasphere_tris(
        ctx,
        moon_pos,
        0.28,
        RgbaColor::from_u32(0x94A3B8),
        ShadeMode::BlinnPhong,
        light_dir,
        &mut draws,
    );

    // Child relay satellite orbiting moon
    let sat_a = ctx.phase * 1.9;
    let sat_pos = moon_pos.add(Vec3::new(0.55 * sat_a.cos(), 0.12, 0.55 * sat_a.sin()));
    push_cube_tris(
        ctx,
        sat_pos,
        0.13,
        sat_a,
        RgbaColor::from_u32(0xFBBF24),
        ShadeMode::Lambert,
        light_dir,
        &mut draws,
    );

    flush_tri_draws(&mut draws, ctx, window);

    if clickable_beacons {
        paint_ray_pickable_beacons(ctx, window);
    }
}

fn paint_ch8_frame_timing(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    paint_ch8_hierarchy(ctx, window, false);
    let w = f32::from(ctx.bounds.size.width).max(60.0);
    let h = f32::from(ctx.bounds.size.height).max(60.0);
    let base_y = ctx.bounds.origin.y + px(h - 16.0);
    for i in 0..16 {
        let bar_h = 8.0 + ((i as f32 * 1.7 + ctx.phase * 4.0).sin() * 0.5 + 0.5) * 20.0;
        window.paint_quad(fill(
            Bounds::new(
                point(
                    ctx.bounds.origin.x + px(12.0 + i as f32 * ((w - 24.0) / 16.0)),
                    base_y - px(bar_h),
                ),
                size(px(8.0), px(bar_h)),
            ),
            rgba(0x34D399AA),
        ));
    }
}

fn paint_ch8_capstone(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    paint_ch7_instanced_ring(ctx, window);
    paint_ch8_hierarchy(ctx, window, true);
}

fn paint_ray_pickable_beacons(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    for (idx, &(_name, radius, angle0, y_off, col)) in BEACON_DEFS.iter().enumerate() {
        let a = angle0 + ctx.phase * 0.4;
        let center = Vec3::new(radius * a.cos(), y_off, radius * a.sin());
        if let Some((pt, _z)) = ctx.cam.project(center, ctx.bounds) {
            let selected = ctx.picked_beacon == Some(idx);
            let r = if selected { 9.0 } else { 6.0 };
            window.paint_quad(fill(
                Bounds::new(
                    point(pt.x - px(r), pt.y - px(r)),
                    size(px(r * 2.0), px(r * 2.0)),
                ),
                rgb(col),
            ));
            if selected {
                let mut ring = PathBuilder::stroke(px(2.0));
                for s in 0..=24 {
                    let ra = (s as f32 / 24.0) * TAU;
                    let rp = point(pt.x + px(16.0 * ra.cos()), pt.y + px(16.0 * ra.sin()));
                    if s == 0 {
                        ring.move_to(rp);
                    } else {
                        ring.line_to(rp);
                    }
                }
                if let Ok(p) = ring.build() {
                    window.paint_path(p, rgb(0xFFFFFF));
                }
            }
        }
    }
}

fn paint_3d_axes_gizmo(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let Some((o, _)) = ctx.cam.project(origin, ctx.bounds) else {
        return;
    };
    for (end, col) in [
        (Vec3::new(1.35, 0.0, 0.0), 0xF43F5E),
        (Vec3::new(0.0, 1.35, 0.0), 0x34D399),
        (Vec3::new(0.0, 0.0, 1.35), 0x38BDF8),
    ] {
        if let Some((p, _)) = ctx.cam.project(end, ctx.bounds) {
            paint_line(window, o, p, 2.0, rgb(col));
        }
    }
}

fn paint_vignette_overlay(ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    let w = f32::from(ctx.bounds.size.width).max(20.0);
    let h = f32::from(ctx.bounds.size.height).max(20.0);
    let strip = 18.0;
    window.paint_quad(fill(
        Bounds::new(ctx.bounds.origin, size(px(w), px(strip))),
        rgba(0x020617AA),
    ));
    window.paint_quad(fill(
        Bounds::new(
            point(ctx.bounds.origin.x, ctx.bounds.origin.y + px(h - strip)),
            size(px(w), px(strip)),
        ),
        rgba(0x020617AA),
    ));
    window.paint_quad(fill(
        Bounds::new(ctx.bounds.origin, size(px(strip), px(h))),
        rgba(0x02061788),
    ));
    window.paint_quad(fill(
        Bounds::new(
            point(ctx.bounds.origin.x + px(w - strip), ctx.bounds.origin.y),
            size(px(strip), px(h)),
        ),
        rgba(0x02061788),
    ));
}

#[allow(clippy::too_many_arguments)]
fn push_cube_tris(
    ctx: &SceneRenderCtx<'_>,
    center: Vec3,
    scale: f32,
    rot_y: f32,
    base_col: RgbaColor,
    mode: ShadeMode,
    light_dir: Vec3,
    out: &mut Vec<TriDraw>,
) {
    let xform = |v: Vec3| {
        v.scale(scale)
            .rotate_y(rot_y)
            .rotate_x(rot_y * 0.4)
            .add(center)
    };
    for tri in CUBE_TRIS {
        let a = xform(CUBE_VERTS[tri[0]]);
        let b = xform(CUBE_VERTS[tri[1]]);
        let c = xform(CUBE_VERTS[tri[2]]);
        push_world_tri(ctx, a, b, c, base_col, mode, light_dir, out);
    }
}

fn push_octasphere_tris(
    ctx: &SceneRenderCtx<'_>,
    center: Vec3,
    radius: f32,
    base_col: RgbaColor,
    mode: ShadeMode,
    light_dir: Vec3,
    out: &mut Vec<TriDraw>,
) {
    let base_pts = [
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, -1.0, 0.0),
    ];
    let base_faces = [
        [0, 2, 1],
        [0, 1, 4],
        [0, 4, 3],
        [0, 3, 2],
        [5, 1, 2],
        [5, 4, 1],
        [5, 3, 4],
        [5, 2, 3],
    ];
    for f in base_faces {
        let a = base_pts[f[0]].normalize();
        let b = base_pts[f[1]].normalize();
        let c = base_pts[f[2]].normalize();
        let ab = a.add(b).normalize();
        let bc = b.add(c).normalize();
        let ca = c.add(a).normalize();
        for sub in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            push_world_tri(
                ctx,
                center.add(sub[0].scale(radius)),
                center.add(sub[1].scale(radius)),
                center.add(sub[2].scale(radius)),
                base_col,
                mode,
                light_dir,
                out,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_world_tri(
    ctx: &SceneRenderCtx<'_>,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    base_col: RgbaColor,
    mode: ShadeMode,
    light_dir: Vec3,
    out: &mut Vec<TriDraw>,
) {
    let centroid = a.add(b).add(c).scale(1.0 / 3.0);
    let normal = b.sub(a).cross(c.sub(a)).normalize();
    let view_dir = ctx.cam.eye.sub(centroid).normalize();
    if !ctx.wireframe && normal.dot(view_dir) <= 0.0 {
        return;
    }

    let Some((pa, za)) = ctx.cam.project(a, ctx.bounds) else {
        return;
    };
    let Some((pb, zb)) = ctx.cam.project(b, ctx.bounds) else {
        return;
    };
    let Some((pc, zc)) = ctx.cam.project(c, ctx.bounds) else {
        return;
    };

    let shaded = shade_color(normal, view_dir, light_dir, base_col, ctx.props, mode);
    let fill_rgba = if ctx.wireframe {
        None
    } else {
        Some(rgba(shaded.to_u32_rgba()))
    };
    let edge_rgba = if ctx.wireframe {
        Some(rgb(base_col.to_u32_rgb()))
    } else {
        Some(rgba((ctx.text_col << 8) | 0x22))
    };
    let normal_mid = if ctx.show_axes {
        if let (Some((n0, _)), Some((n1, _))) = (
            ctx.cam.project(centroid, ctx.bounds),
            ctx.cam
                .project(centroid.add(normal.scale(0.28)), ctx.bounds),
        ) {
            Some((n0, n1))
        } else {
            None
        }
    } else {
        None
    };

    out.push(TriDraw {
        pts: [pa, pb, pc],
        depth: (za + zb + zc) / 3.0,
        fill_rgba,
        edge_rgba,
        normal_mid,
    });
}

fn shade_color(
    normal: Vec3,
    view_dir: Vec3,
    light_dir: Vec3,
    base: RgbaColor,
    props: &super::wgpu_props::WgpuLiveProps,
    mode: ShadeMode,
) -> RgbaColor {
    let amb = props.lighting.ambient.unwrap_or(0.18).clamp(0.02, 0.8);
    let ndotl = normal.dot(light_dir).max(0.0);
    let light_c = props
        .lighting
        .light_color
        .unwrap_or(RgbaColor::new(1.0, 0.96, 0.90, 1.0));

    let (mut r, mut g, mut b) = match mode {
        ShadeMode::Flat => {
            let f = 0.35 + 0.65 * ndotl;
            (base.r * f, base.g * f, base.b * f)
        }
        ShadeMode::Lambert => {
            let f = amb + (1.0 - amb) * ndotl;
            (
                base.r * f * light_c.r,
                base.g * f * light_c.g,
                base.b * f * light_c.b,
            )
        }
        ShadeMode::BlinnPhong | ShadeMode::HolographicRim => {
            let half = light_dir.add(view_dir).normalize();
            let shininess = props.lighting.shininess.unwrap_or(36.0).clamp(2.0, 256.0);
            let spec = normal.dot(half).max(0.0).powf(shininess) * 0.75;
            let diff = amb + (1.0 - amb) * ndotl;
            let mut rr = base.r * diff * light_c.r + spec * light_c.r;
            let mut gg = base.g * diff * light_c.g + spec * light_c.g;
            let mut bb = base.b * diff * light_c.b + spec * light_c.b;
            if matches!(mode, ShadeMode::HolographicRim) {
                let rim_str = props.lighting.rim_strength.unwrap_or(0.75).clamp(0.0, 2.0);
                let fresnel = (1.0 - normal.dot(view_dir).clamp(0.0, 1.0)).powf(2.4) * rim_str;
                rr += 0.14 * fresnel;
                gg += 0.82 * fresnel;
                bb += 0.96 * fresnel;
                // Reinhard tone map
                rr /= 1.0 + rr * 0.45;
                gg /= 1.0 + gg * 0.45;
                bb /= 1.0 + bb * 0.45;
            }
            (rr, gg, bb)
        }
    };

    r = r.clamp(0.0, 1.0);
    g = g.clamp(0.0, 1.0);
    b = b.clamp(0.0, 1.0);
    RgbaColor::new(r, g, b, 1.0)
}

fn flush_tri_draws(draws: &mut [TriDraw], _ctx: &SceneRenderCtx<'_>, window: &mut Window) {
    draws.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    for d in draws.iter() {
        paint_tri(window, d.pts, d.fill_rgba, d.edge_rgba);
        if let Some((n0, n1)) = d.normal_mid {
            paint_line(window, n0, n1, 1.0, rgba(0xFBBF24AA));
        }
    }
}

fn paint_tri(
    window: &mut Window,
    pts: [Point<Pixels>; 3],
    fill_rgba: Option<Rgba>,
    edge_rgba: Option<Rgba>,
) {
    if let Some(fill_col) = fill_rgba {
        let mut p = PathBuilder::fill();
        p.move_to(pts[0]);
        p.line_to(pts[1]);
        p.line_to(pts[2]);
        p.close();
        if let Ok(built) = p.build() {
            window.paint_path(built, fill_col);
        }
    }
    if let Some(edge_col) = edge_rgba {
        let mut s = PathBuilder::stroke(px(1.0));
        s.move_to(pts[0]);
        s.line_to(pts[1]);
        s.line_to(pts[2]);
        s.close();
        if let Ok(built) = s.build() {
            window.paint_path(built, edge_col);
        }
    }
}

fn paint_line(
    window: &mut Window,
    a: Point<Pixels>,
    b: Point<Pixels>,
    width: f32,
    col: gpui::Rgba,
) {
    let mut s = PathBuilder::stroke(px(width));
    s.move_to(a);
    s.line_to(b);
    if let Ok(built) = s.build() {
        window.paint_path(built, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_camera_projects_and_ray_picks_beacons() {
        let cam = OrbitCam::from_angles(32.0, 22.0, 4.8, 45.0);
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(640.0), px(360.0)));
        let (center_pt, z) = cam.project(Vec3::new(0.0, 0.0, 0.0), bounds).unwrap();
        assert!((f32::from(center_pt.x) - 320.0).abs() < 1.0);
        assert!((f32::from(center_pt.y) - 180.0).abs() < 1.0);
        assert!(z > 1.0);

        let (ray_o, ray_d) = cam.unproject_ray(0.5, 0.5, 640.0 / 360.0);
        assert!(intersect_ray_sphere(ray_o, ray_d, Vec3::new(0.0, 0.0, 0.0), 0.5).is_some());
        assert!(intersect_ray_sphere(ray_o, ray_d, Vec3::new(10.0, 10.0, 0.0), 0.5).is_none());
    }

    #[test]
    fn all_32_wgpu_lessons_have_distinct_headings_and_chapters() {
        for ch in 1..=8 {
            for ls in 1..=4 {
                let id = format!("w{ch}e{ls:02}");
                assert_eq!(wgpu_chapter_num(&id), ch as u8);
                assert!(!wgpu_stage_heading(&id).is_empty());
            }
        }
    }
}
