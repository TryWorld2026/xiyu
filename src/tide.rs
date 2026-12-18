//! 此刻层与潮线：当前默认画在奶油的暖白纸面上，用克制的暖橙细线表达真实状态。
//!
//! 旧汐光的深色玻璃与冷青水光保留给已有设置作兼容；它的绘制逻辑不再用于新安装。
//! 画面时间由调用方给，关掉动画时会停在同一个可读的帧；此刻层让位时不请求重绘。

use crate::model::Dock;
use crate::moment::{Arbiter, Signal};
use crate::paint::{Card, H};
use crate::theme::W;
use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Stroke};
use std::f32::consts::{PI, TAU};

pub(crate) struct Runtime {
    arbiter: Arbiter,
    /// 当前显示的专辑色；只做缓慢趋近，不因每帧重复取色而抖动。
    album: [f32; 3],
    album_target: [f32; 3],
    album_key: Option<(egui::TextureId, String)>,
}

const NEUTRAL_ALBUM: [f32; 3] = [0.56, 0.82, 0.90];

impl Default for Runtime {
    fn default() -> Self {
        Self {
            arbiter: Arbiter::default(),
            album: NEUTRAL_ALBUM,
            album_target: NEUTRAL_ALBUM,
            album_key: None,
        }
    }
}

impl Runtime {
    /// 真正的封面到位后才取色；同一张图只计算一次。无封面用中性冷色，
    /// 不按歌名编造一种「专辑色」。
    pub(crate) fn observe_artwork(&mut self, art: Option<(egui::TextureId, &str, &egui::ColorImage)>) {
        let key = art.map(|(texture, title, _)| (texture, title.to_owned()));
        if self.album_key == key {
            return;
        }
        self.album_target = art
            .map(|(_, _, image)| crate::fluid::Fluid::tint_from_image(image))
            .filter(|rgb| rgb.iter().all(|v| v.is_finite()))
            .unwrap_or(NEUTRAL_ALBUM);
        self.album_key = key;
    }

    pub(crate) fn step(&mut self, signals: &[Signal], dt: f32) {
        self.step_frame(signals, dt, true);
    }

    pub(crate) fn step_frame(&mut self, signals: &[Signal], dt: f32, animate: bool) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        if animate && dt > 0.0 {
            let k = 1.0 - (-dt / 0.16).exp();
            for (now, target) in self.album.iter_mut().zip(self.album_target) {
                *now += (target - *now) * k;
            }
        } else if !animate {
            self.album = self.album_target;
        }
        self.arbiter.step(signals, dt as f64);
    }

    pub(crate) fn visible(&self) -> Option<(Signal, f32)> {
        self.arbiter.visible().map(|(signal, alpha)| (signal.clone(), alpha))
    }

    pub(crate) fn appearance(&self) -> Appearance {
        let (signal, opacity) = match self.visible() {
            Some((signal, opacity)) => (Some(signal), opacity),
            None => (None, 0.0),
        };
        Appearance { signal, opacity, tint: self.album }
    }
}

/// 绘制潮线所需的当前真实状态。没有信号时只留下低亮静态水线。
pub(crate) struct Appearance {
    pub(crate) signal: Option<Signal>,
    pub(crate) opacity: f32,
    pub(crate) tint: [f32; 3],
}

fn rgba(color: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

const ICE: Color32 = Color32::from_rgb(143, 231, 241);
const WARM: Color32 = Color32::from_rgb(255, 197, 139);
const SOFT: Color32 = Color32::from_rgb(173, 214, 223);
const INK: Color32 = Color32::from_rgb(239, 250, 252);
const ROSE: Color32 = Color32::from_rgb(255, 145, 161);
const AMBER: Color32 = Color32::from_rgb(255, 207, 140);

// 奶油画布上的最终颜色：暖白纸、深棕字、焙茶色辅助文字与少量陶土橙。
// 这一组不交给深色主题的换色器，所有透明度都按浅底直接指定。
const W_PAPER: Color32 = Color32::from_rgb(255, 243, 228);
const W_INK: Color32 = Color32::from_rgb(54, 38, 27);
const W_SUB: Color32 = Color32::from_rgb(122, 95, 76);
const W_TRACK: Color32 = Color32::from_rgb(174, 143, 116);
const W_LINE: Color32 = Color32::from_rgb(151, 128, 108);
const W_ACCENT: Color32 = Color32::from_rgb(184, 91, 39);
const W_ACCENT_DEEP: Color32 = Color32::from_rgb(150, 68, 28);
const W_REST: Color32 = Color32::from_rgb(89, 112, 77);
const W_OCHRE: Color32 = Color32::from_rgb(151, 99, 35);
const W_DANGER: Color32 = Color32::from_rgb(158, 70, 56);
const W_COVER: Color32 = Color32::from_rgb(239, 222, 201);

/// 深海玻璃：上面更暗，屏幕边缘透出微弱的冷光。
fn ink(x: f32, y: f32, time: f32) -> Color32 {
    let horizon = 0.56 + 0.07 * (x * 4.3 + time * 0.28).sin();
    let band = (-((y - horizon) / 0.32).powi(2)).exp();
    let shimmer = 0.5 + 0.5 * (x * 8.6 - time * 0.82 + y * 2.9).sin();
    let ember = (0.5 + 0.5 * (x * 6.2 + time * 0.46 + 0.7).sin()).powi(2);
    let cool = band * (0.30 + 0.70 * shimmer);
    let warm = band * ember;
    let r = 5.0 + 5.0 * (1.0 - y) + 29.0 * cool + 70.0 * warm;
    let g = 11.0 + 9.0 * (1.0 - y) + 61.0 * cool + 36.0 * warm;
    let b = 21.0 + 14.0 * (1.0 - y) + 82.0 * cool + 12.0 * warm;
    Color32::from_rgb(r.min(255.0) as u8, g.min(255.0) as u8, b.min(255.0) as u8)
}

/// 实际专辑色先提亮、与冷色底光混合一点，深色封面也仍是一条可辨认的光。
fn album_accent(tint: [f32; 3]) -> Color32 {
    let channel = |v: f32, neutral: f32| ((v.clamp(0.0, 1.0) * 0.82 + neutral * 0.18) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(channel(tint[0], 0.80), channel(tint[1], 0.92), channel(tint[2], 0.96))
}

/// 圆角岛的完整闭合轮廓，从顶边中点顺时针绕过右侧、底边和左侧。
fn rounded_loop(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.max(0.0).min(rect.width().min(rect.height()) * 0.5);
    let mut points = vec![pos2(rect.center().x, rect.top())];
    let corners = [
        (pos2(rect.right() - r, rect.top() + r), -PI * 0.5),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (pos2(rect.left() + r, rect.bottom() - r), PI * 0.5),
        (pos2(rect.left() + r, rect.top() + r), PI),
    ];
    for (center, start) in corners {
        for i in 0..=8 {
            let angle = start + PI * 0.5 * i as f32 / 8.0;
            points.push(pos2(center.x + r * angle.cos(), center.y + r * angle.sin()));
        }
    }
    points.push(pos2(rect.center().x, rect.top()));
    points
}

/// 按弧长取样的一次性轮廓；只描述屏幕上的几何，不持有任务或播放状态。
struct Ribbon {
    points: Vec<Pos2>,
    lengths: Vec<f32>,
    total: f32,
    closed: bool,
}

impl Ribbon {
    fn new(points: Vec<Pos2>, map: &crate::shape::EdgeMap, closed: bool) -> Option<Self> {
        let mut screen = Vec::with_capacity(points.len() + 1);
        for point in points {
            let point = map.apply(point);
            if screen.last().is_none_or(|last: &Pos2| last.distance(point) > 0.02) {
                screen.push(point);
            }
        }
        if closed && screen.len() > 1 {
            if screen.last().unwrap().distance(screen[0]) > 0.02 {
                screen.push(screen[0]);
            }
        }
        if screen.len() < 2 { return None; }
        let mut lengths = Vec::with_capacity(screen.len());
        let mut total = 0.0;
        lengths.push(0.0);
        for pair in screen.windows(2) {
            total += pair[0].distance(pair[1]);
            lengths.push(total);
        }
        (total > 0.5).then_some(Self { points: screen, lengths, total, closed })
    }

    fn at(&self, u: f32) -> Pos2 {
        let u = if self.closed { u.rem_euclid(1.0) } else { u.clamp(0.0, 1.0) };
        let target = u * self.total;
        let next = self.lengths.partition_point(|length| *length < target);
        if next == 0 { return self.points[0]; }
        if next >= self.lengths.len() { return *self.points.last().unwrap(); }
        let previous = next - 1;
        let span = self.lengths[next] - self.lengths[previous];
        let t = if span > 0.0 { (target - self.lengths[previous]) / span } else { 0.0 };
        self.points[previous].lerp(self.points[next], t.clamp(0.0, 1.0))
    }
}

#[derive(Clone, Copy)]
enum Fade { Flat, Rising, SoftEnds }

impl Fade {
    fn alpha(self, t: f32) -> f32 {
        match self {
            Self::Flat => 1.0,
            Self::Rising => (0.24 + 0.76 * t).powf(1.15),
            Self::SoftEnds => (PI * t).sin().clamp(0.0, 1.0).powf(1.25),
        }
    }
}

/// 一条连续的细光带：横截面上只有中间实、两侧羽化，颜色沿弧长平滑渐变。
/// 不能把许多带羽化的线段叠起来画，否则每个接头都会留下可见的网格痕。
#[allow(clippy::too_many_arguments)]
fn draw_stroke(painter: &egui::Painter, ribbon: &Ribbon, from: f32, to: f32, color: Color32, opacity: f32, width: f32, fade: Fade) {
    let steps = (((to - from) * ribbon.total) / 2.5).ceil().clamp(2.0, 192.0) as usize;
    let points: Vec<(Pos2, f32)> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            (ribbon.at(from + (to - from) * t), t)
        })
        .collect();
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(points.len() * 4);
    mesh.indices.reserve((points.len() - 1) * 18);
    let half = width * 0.5;
    let feather = 0.65;
    for (i, &(point, t)) in points.iter().enumerate() {
        let previous = points[i.saturating_sub(1)].0;
        let next = points[(i + 1).min(points.len() - 1)].0;
        let delta = next - previous;
        let direction = if delta.length_sq() > 1e-10 { delta.normalized() } else { vec2(1.0, 0.0) };
        let normal = vec2(-direction.y, direction.x);
        let alpha = opacity * fade.alpha(t);
        let solid = rgba(color, alpha);
        let clear = rgba(color, 0.0);
        mesh.colored_vertex(point + normal * (half + feather), clear);
        mesh.colored_vertex(point + normal * half, solid);
        mesh.colored_vertex(point - normal * half, solid);
        mesh.colored_vertex(point - normal * (half + feather), clear);
    }
    for i in 0..points.len() - 1 {
        let base = (i * 4) as u32;
        for j in 0..3 {
            mesh.add_triangle(base + j, base + j + 1, base + 4 + j);
            mesh.add_triangle(base + j + 1, base + 5 + j, base + 4 + j);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// 沿弧长渐变；宽的淡晕垫在细芯下面，末端不出现一块硬光斑。
#[allow(clippy::too_many_arguments)]
fn draw_range(painter: &egui::Painter, ribbon: &Ribbon, from: f32, to: f32, color: Color32, opacity: f32, width: f32, fade: Fade) {
    if !(to > from) || opacity <= 0.002 || width <= 0.0 { return; }
    draw_stroke(painter, ribbon, from, to, color, opacity * 0.22, width * 3.8, fade);
    draw_stroke(painter, ribbon, from, to, color, opacity, width, fade);
}

fn head_light(painter: &egui::Painter, point: Pos2, color: Color32, opacity: f32, radius: f32) {
    if opacity <= 0.002 { return; }
    painter.circle_filled(point, radius * 3.2, rgba(color, opacity * 0.18));
    painter.circle_filled(point, radius, rgba(color, opacity * 0.96));
    painter.circle_filled(point, radius * 0.44, rgba(Color32::WHITE, opacity * 0.72));
}

/// 非确定进度：只让光点沿已知轮廓走，不换算成百分比。
/// 附着式从一端淡入、从另一端离开；圆角闭合岛环绕。停用动画时停在同一段固定光弧。
fn draw_running_light(painter: &egui::Painter, ribbon: &Ribbon, time: f32, speed: f32, tail: f32, color: Color32, opacity: f32, motion: bool) {
    if opacity <= 0.002 { return; }
    if !motion {
        let from = 0.5 - tail * 0.5;
        draw_range(painter, ribbon, from, from + tail, color, opacity * 0.94, 1.7, Fade::SoftEnds);
        return;
    }
    let (head, start) = if ribbon.closed {
        let head = (time * speed).rem_euclid(1.0);
        (head, head - tail)
    } else {
        let phase = (time * speed).rem_euclid(1.0 + tail);
        (phase.min(1.0), (phase - tail).max(0.0))
    };
    if head <= start + 0.0001 { return; }
    draw_range(painter, ribbon, start, head, color, opacity * 0.98, 1.65, Fade::Rising);
    head_light(painter, ribbon.at(head), color, opacity, 1.5);
}

/// 固定在底边中央的一段光，无呼吸、无移动。返回段中心，供不可见百分比的静态灯标使用。
fn fixed_segment(painter: &egui::Painter, ribbon: &Ribbon, length: f32, color: Color32, opacity: f32, width: f32) -> Pos2 {
    let center = 0.5;
    let from = (center - length * 0.5).max(0.0);
    let to = (center + length * 0.5).min(1.0);
    draw_range(painter, ribbon, from, to, color, opacity, width, Fade::SoftEnds);
    ribbon.at(center)
}

/// 真进度才画「走过的弧长」。弧长就是比例的线性映射，不另行美化或舍入成整数。
fn progress_arc(painter: &egui::Painter, ribbon: &Ribbon, ratio: f64, color: Color32, opacity: f32, width: f32) {
    if !ratio.is_finite() { return; }
    let ratio = ratio.clamp(0.0, 1.0) as f32;
    draw_range(painter, ribbon, 0.0, 1.0, color, opacity * 0.14, width * 0.72, Fade::Flat);
    if ratio > 0.0001 {
        draw_range(painter, ribbon, 0.0, ratio, color, opacity * 0.96, width, Fade::Rising);
        head_light(painter, ribbon.at(ratio), color, opacity * 0.88, width * 0.92);
    }
}

// 奶油潮线只画实芯和边缘羽化，不叠宽晕；状态色都是浅底上的最终色。
#[allow(clippy::too_many_arguments)]
fn warm_range(painter: &egui::Painter, ribbon: &Ribbon, from: f32, to: f32, color: Color32, opacity: f32, width: f32, fade: Fade) {
    if !(to > from) || opacity <= 0.002 || width <= 0.0 { return; }
    draw_stroke(painter, ribbon, from, to, color, opacity, width, fade);
}

fn warm_tip(painter: &egui::Painter, point: Pos2, color: Color32, opacity: f32, radius: f32) {
    if opacity <= 0.002 { return; }
    painter.circle_filled(point, radius, rgba(color, opacity));
}

fn warm_running(painter: &egui::Painter, ribbon: &Ribbon, time: f32, speed: f32, tail: f32, color: Color32, opacity: f32, motion: bool) {
    if opacity <= 0.002 { return; }
    if !motion {
        let from = 0.5 - tail * 0.5;
        warm_range(painter, ribbon, from, from + tail, color, opacity * 0.94, 1.65, Fade::SoftEnds);
        return;
    }
    let (head, start) = if ribbon.closed {
        let head = (time * speed).rem_euclid(1.0);
        (head, head - tail)
    } else {
        let phase = (time * speed).rem_euclid(1.0 + tail);
        (phase.min(1.0), (phase - tail).max(0.0))
    };
    if head <= start + 0.0001 { return; }
    warm_range(painter, ribbon, start, head, color, opacity * 0.96, 1.55, Fade::Rising);
    warm_tip(painter, ribbon.at(head), color, opacity * 0.88, 1.05);
}

fn warm_progress(painter: &egui::Painter, ribbon: &Ribbon, ratio: f64, color: Color32, opacity: f32, width: f32) {
    if !ratio.is_finite() { return; }
    let ratio = ratio.clamp(0.0, 1.0) as f32;
    warm_range(painter, ribbon, 0.0, 1.0, color, opacity * 0.17, width * 0.72, Fade::Flat);
    if ratio > 0.0001 {
        warm_range(painter, ribbon, 0.0, ratio, color, opacity * 0.96, width, Fade::Rising);
        warm_tip(painter, ribbon.at(ratio), color, opacity * 0.86, width * 0.55);
    }
}

/// 奶油表面的一条潮线：常态只是暖纸上的一道浅茶色边，状态到来时才局部上色。
/// 与 `paint_body` 分开，纸面仍由通用奶油皮肤绘制；这里只叠加轮廓上的真实表达。
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_warm_contour(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    notch: Option<(Dock, f32, f32)>,
    time: f32,
    motion: bool,
    look: &Appearance,
) {
    if rect.width() < 8.0 || rect.height() < 4.0 { return; }
    let radius = radius.min(rect.width().min(rect.height()) * 0.5);
    let (dock, flare, flare_h) = notch.unwrap_or((Dock::Top, 0.0, 0.5));
    let (map, frame) = crate::shape::EdgeMap::of(rect, dock);
    let inset = 1.15_f32.min(rect.width() * 0.12).min(rect.height() * 0.20);
    let line_rect = frame.shrink(inset);
    let line_radius = (radius - inset).max(0.0);
    let points = if notch.is_none() {
        rounded_loop(line_rect, line_radius)
    } else if dock == Dock::Top {
        crate::shape::outline(line_rect, flare, flare_h, line_radius)
    } else {
        crate::shape::outline_docked(line_rect, dock, flare, flare_h, line_radius)
    };
    let Some(ribbon) = Ribbon::new(points, &map, notch.is_none()) else { return; };
    warm_range(painter, &ribbon, 0.0, 1.0, W_LINE, 0.30, 0.90, Fade::Flat);
    let Some(signal) = look.signal.as_ref() else { return; };
    let alpha = look.opacity.clamp(0.0, 1.0);
    if alpha <= 0.002 { return; }
    match signal {
        Signal::Focus { rest, remaining, total, .. } => {
            let accent = if *rest { W_REST } else { W_ACCENT };
            warm_progress(painter, &ribbon, *remaining / total, accent, alpha, 1.65);
        }
        Signal::Media { elapsed, duration, .. } => match (*elapsed, *duration) {
            (Some(elapsed), Some(duration)) if elapsed.is_finite() && duration.is_finite() && duration > 0.0 => {
                warm_progress(painter, &ribbon, elapsed / duration, W_ACCENT, alpha, 1.7);
            }
            // 没有可信时长就不画进度，只留一段低对比暖线表示音乐仍在。
            _ => warm_range(painter, &ribbon, 0.0, 1.0, W_ACCENT, alpha * 0.36, 1.25, Fade::Flat),
        },
        Signal::Agent { waiting, submitting, failed, running, .. } => {
            if *failed {
                let from = 0.38_f32;
                warm_range(painter, &ribbon, from, from + 0.24, W_DANGER, alpha * 0.94, 1.65, Fade::SoftEnds);
                warm_tip(painter, ribbon.at(0.5), W_DANGER, alpha * 0.78, 1.2);
            } else if *submitting {
                warm_running(painter, &ribbon, time, 0.82, 0.16, W_OCHRE, alpha * 0.92, motion);
            } else if *running {
                warm_running(painter, &ribbon, time, 0.24, 0.24, W_ACCENT, alpha * 0.94, motion);
            } else if *waiting > 0 {
                let length = if *waiting > 1 { 0.32 } else { 0.24 };
                let from = 0.5 - length * 0.5;
                warm_range(painter, &ribbon, from, from + length, W_ACCENT_DEEP, alpha * 0.95, 1.7, Fade::SoftEnds);
                warm_tip(painter, ribbon.at(0.5), W_ACCENT_DEEP, alpha * 0.82, 1.25);
            }
        }
    }
}

/// 画出完整的汐光岛体并返回它的绘制槽位（由 `App::paint_body` 用作主体）。
pub(crate) fn paint_body(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    notch: Option<(Dock, f32, f32)>,
    feather: f32,
    time: f32,
    motion: bool,
    look: &Appearance,
) -> egui::layers::ShapeIdx {
    let radius = radius.min(rect.width().min(rect.height()) * 0.5);
    let (dock, flare, flare_h) = notch.unwrap_or((Dock::Top, 0.0, 0.5));
    let (map, frame) = crate::shape::EdgeMap::of(rect, dock);
    let mut rows = crate::shape::sections(frame, flare, flare_h, radius);
    if notch.is_none() {
        let mid = frame.center().y;
        rows.retain(|row| row.0 > mid && row.0 >= frame.bottom() - radius);
        let top = rows.iter().rev().map(|&(y, left, right)| (2.0 * mid - y, left, right)).collect::<Vec<_>>();
        rows.splice(..0, top);
    }
    let mut mesh = crate::shape::shade_mesh(frame, rows, feather, &|x, y| {
        let point = map.apply(pos2(x, y)) - rect.min;
        ink(point.x / rect.width().max(1.0), point.y / rect.height().max(1.0), time)
    });
    if dock != Dock::Top {
        for vertex in &mut mesh.vertices {
            vertex.pos = map.apply(vertex.pos);
        }
    }
    let fill = painter.add(egui::Shape::mesh(mesh));

    // 一道很轻的边，像玻璃杯沿接住窗口的光；不压过内部内容。
    let edge = rect.shrink(0.5);
    if edge.width() > 2.0 && edge.height() > 2.0 {
        let rim = Color32::from_rgba_unmultiplied(153, 215, 232, 44);
        if notch.is_none() {
            painter.rect_stroke(edge, (radius - 0.5).max(0.0), Stroke::new(1.0, rim), egui::StrokeKind::Inside);
        } else if dock == Dock::Top {
            painter.add(egui::Shape::line(crate::shape::outline(edge, flare, flare_h, (radius - 0.5).max(0.0)), Stroke::new(1.0, rim)));
        } else {
            painter.add(egui::Shape::line(crate::shape::outline_docked(edge, dock, flare, flare_h, (radius - 0.5).max(0.0)), Stroke::new(1.0, rim)));
        }
        let inset = 1.1_f32.min(edge.width() * 0.25).min(edge.height() * 0.25);
        let line_rect = frame.shrink(inset);
        let line_radius = (radius - inset).max(0.0);
        let points = if notch.is_none() {
            rounded_loop(line_rect, line_radius)
        } else {
            crate::shape::outline(line_rect, flare, flare_h, line_radius)
        };
        if let Some(ribbon) = Ribbon::new(points, &map, notch.is_none()) {
            paint_contour(painter, &ribbon, time, motion, look);
        }
    }
    fill
}

/// 潮线是状态，不是随机流光：空闲只留静态暗线；真进度决定弧长；
/// 等用户的事固定在中段，只有确实在运行/提交的任务才使用不定光点。
fn paint_contour(painter: &egui::Painter, ribbon: &Ribbon, time: f32, motion: bool, look: &Appearance) {
    draw_range(painter, ribbon, 0.0, 1.0, SOFT, 0.15, 0.95, Fade::Flat);
    let Some(signal) = look.signal.as_ref() else { return; };
    let alpha = look.opacity.clamp(0.0, 1.0);
    if alpha <= 0.002 { return; }
    match signal {
        Signal::Focus { rest, remaining, total, .. } => {
            let accent = if *rest { WARM } else { ICE };
            progress_arc(painter, ribbon, *remaining / total, accent, alpha, 1.7);
        }
        Signal::Media { elapsed, duration, .. } => {
            let accent = album_accent(look.tint);
            match (*elapsed, *duration) {
                (Some(elapsed), Some(duration)) if elapsed.is_finite() && duration.is_finite() && duration > 0.0 => {
                    progress_arc(painter, ribbon, elapsed / duration, accent, alpha, 1.75);
                }
                // 没有可信时长就不画进度；整圈低亮只说明「有封面主色正在播放」。
                _ => draw_range(painter, ribbon, 0.0, 1.0, accent, alpha * 0.42, 1.3, Fade::Flat),
            }
        }
        Signal::Agent { waiting, submitting, failed, running, .. } => {
            if *failed {
                let center = fixed_segment(painter, ribbon, 0.24, ROSE, alpha * 0.94, 1.7);
                head_light(painter, center, ROSE, alpha * 0.70, 1.25);
            } else if *submitting {
                draw_running_light(painter, ribbon, time, 0.82, 0.16, AMBER, alpha * 0.94, motion);
            } else if *running {
                draw_running_light(painter, ribbon, time, 0.24, 0.24, ICE, alpha * 0.96, motion);
            } else if *waiting > 0 {
                let length = if *waiting > 1 { 0.32 } else { 0.24 };
                let center = fixed_segment(painter, ribbon, length, WARM, alpha * 0.96, 1.75);
                // 固定的暖色灯标；不要随时间改变亮度或位置。
                head_light(painter, center, WARM, alpha * 0.82, 1.3);
            }
        }
    }
}

fn clock(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    if total >= 3600 {
        format!("{}:{:02}:{:02}", total / 3600, total % 3600 / 60, total % 60)
    } else {
        format!("{:02}:{:02}", total / 60, total % 60)
    }
}

fn focus(c: &Card, title: &str, rest: bool, remaining: f32, total: f32, _time: f32) {
    let total = total.max(1.0);
    let left = remaining.clamp(0.0, total);
    let ratio = (left / total).clamp(0.0, 1.0);
    let accent = if rest { WARM } else { ICE };
    c.glow(27.0, 15.0, 19.0, rgba(accent, 0.13));
    c.track(27.0, 15.0, 10.5, 2.0, rgba(accent, 0.17));
    if ratio > 0.004 {
        c.arc(27.0, 15.0, 10.5, -PI * 0.5, -PI * 0.5 + TAU * ratio, 2.3, rgba(accent, 0.94));
    }
    c.circle(27.0, 15.0, 2.6, rgba(accent, 0.96));
    c.circle(27.0, 15.0, 1.1, Color32::from_rgb(6, 19, 29));
    let paused = crate::tr!("已暂停", "Paused");
    let title = if title.trim().is_empty() { paused } else { title };
    let countdown = clock(f64::from(left));
    let countdown_w = c.text_w(&countdown, 13.2, W::Semibold);
    let title_w = (232.0 - 48.0 - countdown_w - 10.0).max(60.0);
    c.centered_text(48.0, 10.3, &c.fit(title, 11.6, W::Semibold, title_w), 11.6, W::Semibold, INK, H::Left);
    let sub = if rest {
        crate::tr!("起身，看看远处", "Stand up and look far away")
    } else {
        crate::tr!("只做眼前这一件事", "Just this one thing for now")
    };
    c.centered_text(48.0, 20.5, &c.fit(sub, 9.6, W::Regular, 142.0), 9.6, W::Regular, rgba(SOFT, 0.86), H::Left);
    c.centered_text(232.0, 10.4, &countdown, 13.2, W::Semibold, accent, H::Right);
    c.centered_text(232.0, 20.6, crate::tr!("本轮剩余", "Left in this round"), 9.3, W::Regular, rgba(SOFT, 0.70), H::Right);
    let x0 = 48.0;
    let x1 = 232.0;
    let y = 26.1;
    c.fill(x0, y - 0.7, x1 - x0, 1.4, 0.7, rgba(accent, 0.13));
    if ratio > 0.002 {
        let width = (x1 - x0) * ratio;
        c.glow(x0 + width, y, 10.0, rgba(accent, 0.18));
        c.fill(x0, y - 0.85, width, 1.7, 0.85, rgba(accent, 0.94));
        c.circle(x0 + width, y, 1.65, Color32::from_rgb(239, 253, 255));
    }
}

fn media(c: &Card, source: &str, title: &str, artist: &str, elapsed: Option<f64>, duration: Option<f64>, artwork: Option<&egui::TextureHandle>, accent: Color32) {
    let w = c.rect(0.0, 0.0, 292.0, 30.0).width() / c.s;
    c.glow(23.0, 15.0, 21.0, rgba(accent, 0.12));
    // 封面：圆角裁切，比例不合时居中裁切而不是拉伸。
    let art = c.rect(10.0, 3.0, 24.0, 24.0);
    c.fill(10.0, 3.0, 24.0, 24.0, 7.5, Color32::from_rgb(22, 57, 72));
    if let Some(texture) = artwork {
        let [iw, ih] = texture.size();
        let iw = iw.max(1) as f32;
        let ih = ih.max(1) as f32;
        let uv = if iw > ih {
            let part = ih / iw;
            Rect::from_min_size(pos2((1.0 - part) * 0.5, 0.0), vec2(part, 1.0))
        } else {
            let part = iw / ih;
            Rect::from_min_size(pos2(0.0, (1.0 - part) * 0.5), vec2(1.0, part))
        };
        c.painter.add(egui::epaint::RectShape::filled(art, 7.5 * c.s, Color32::WHITE).with_texture(texture.id(), uv));
    } else {
        crate::paint::note(c, 22.0, 15.0, 12.0, rgba(accent, 0.90));
    }
    c.stroke(10.0, 3.0, 24.0, 24.0, 7.5, 0.8, rgba(Color32::WHITE, 0.16));
    let shown_title = if title.trim().is_empty() { crate::tr!("正在播放", "Now playing") } else { title };
    let elapsed_text = elapsed.map(clock).unwrap_or_default();
    let elapsed_w = if elapsed_text.is_empty() { 0.0 } else { c.text_w(&elapsed_text, 10.4, W::Semibold) };
    let reserve = if elapsed_w > 0.0 { elapsed_w + 10.0 } else { 0.0 };
    let title_w = (w - 44.0 - 14.0 - reserve).max(40.0);
    c.centered_text(44.0, 10.1, &c.fit(shown_title, 11.7, W::Semibold, title_w), 11.7, W::Semibold, INK, H::Left);
    if let Some(elapsed) = elapsed {
        c.centered_text(w - 14.0, 10.2, &elapsed_text, 10.4, W::Semibold, rgba(SOFT, 0.92), H::Right);
    }
    let secondary = if !artist.trim().is_empty() {
        artist.to_string()
    } else {
        let lower = source.to_ascii_lowercase();
        if lower.contains("cloudmusic") {
            crate::tr!("网易云音乐", "NetEase Cloud Music").to_string()
        } else if lower.contains("qqmusic") || lower.contains("tencent.qqmusic") {
            crate::tr!("QQ 音乐", "QQ Music").to_string()
        } else if lower.contains("kugou") {
            crate::tr!("酷狗音乐", "Kugou Music").to_string()
        } else if source.trim().is_empty() {
            crate::tr!("正在播放", "Now playing").to_string()
        } else {
            source.to_string()
        }
    };
    let sub_w = (w - 44.0 - 14.0 - reserve).max(40.0);
    c.centered_text(44.0, 20.3, &c.fit(&secondary, 9.7, W::Regular, sub_w), 9.7, W::Regular, rgba(SOFT, 0.84), H::Left);
    if let (Some(elapsed), Some(total)) = (elapsed, duration) {
        if total.is_finite() && total > 0.0 {
            let x0 = 44.0;
            let x1 = w - 14.0;
            let y = 26.6;
            let ratio = (elapsed / total).clamp(0.0, 1.0) as f32;
            c.glow(x0 + (x1 - x0) * ratio, y, 7.0, rgba(accent, 0.20));
            c.fill(x0, y - 0.65, x1 - x0, 1.3, 0.65, rgba(accent, 0.13));
            if ratio > 0.001 {
                c.fill(x0, y - 0.75, (x1 - x0) * ratio, 1.5, 0.75, rgba(accent, 0.92));
            }
            c.circle(x0 + (x1 - x0) * ratio, y, 1.5, rgba(Color32::from_rgb(239, 253, 255), 0.95));
        }
    }
}

fn agent(c: &Card, title: &str, waiting: usize, submitting: bool, failed: bool, running: bool, _time: f32) {
    let (accent, status) = if failed {
        (ROSE, crate::tr!("操作未送达", "Not delivered"))
    } else if submitting {
        (AMBER, crate::tr!("正在提交", "Sending"))
    } else if running {
        (ICE, crate::tr!("正在运行", "Running"))
    } else if waiting > 1 {
        (WARM, crate::tr!("多项待确认", "Decisions waiting"))
    } else {
        (WARM, crate::tr!("等你确认", "Your turn"))
    };
    c.glow(28.0, 15.0, 19.0, rgba(accent, 0.14));
    // 菱形潮标：等用户时是暂停符，运行时是一点不表示百分比的冷光。
    let diamond = [pos2(28.0, 6.2), pos2(36.8, 15.0), pos2(28.0, 23.8), pos2(19.2, 15.0)];
    let screen = |point: Pos2| c.pos(point.x, point.y);
    let pts: Vec<Pos2> = diamond.iter().map(|p| screen(*p)).collect();
    c.painter.add(egui::Shape::convex_polygon(pts, rgba(accent, 0.16), Stroke::new(1.2 * c.s, rgba(accent, 0.9))));
    if running && !failed && !submitting {
        c.circle(28.0, 15.0, 3.0, rgba(accent, 0.30));
        c.circle(28.0, 15.0, 1.55, rgba(accent, 0.96));
    } else {
        c.circle(28.0, 12.7, 1.15, rgba(accent, 0.96));
        c.circle(28.0, 17.3, 1.15, rgba(accent, 0.96));
    }
    if waiting > 0 && !failed && !submitting {
        c.circle(35.6, 8.2, 2.45, Color32::from_rgb(7, 21, 31));
        c.circle(35.6, 8.2, 1.75, accent);
    }
    let status_w = c.text_w(status, 9.4, W::Semibold);
    let title_room = (320.0 - 48.0 - 14.0 - status_w - 10.0).max(80.0);
    c.centered_text(48.0, 10.0, &c.fit(title, 11.7, W::Semibold, title_room), 11.7, W::Semibold, INK, H::Left);
    c.centered_text(306.0, 10.4, status, 9.4, W::Semibold, rgba(accent, 0.96), H::Right);
    let detail = if failed {
        crate::tr!("打开汐屿查看详情，或稍后再试", "Open the island for details, or try again later")
    } else if submitting {
        crate::tr!("你的选择正在送往任务", "Your answer is on its way")
    } else if running {
        crate::tr!("正在后台推进，有新进展会告诉你", "Working in the background; new progress will appear here")
    } else {
        crate::tr!("任务在等你点头，确认后继续", "The task continues when you confirm")
    };
    c.centered_text(48.0, 20.1, &c.fit(detail, 9.7, W::Regular, 258.0), 9.7, W::Regular, rgba(SOFT, 0.84), H::Left);
}

fn warm_focus(c: &Card, title: &str, rest: bool, remaining: f32, total: f32) {
    let total = total.max(1.0);
    let left = remaining.clamp(0.0, total);
    let ratio = (left / total).clamp(0.0, 1.0);
    let text_accent = if rest { W_REST } else { W_ACCENT_DEEP };
    // 图标是纸面上的刻度，不抢潮线的状态色；休息时仍整体转绿。
    let icon = if rest { W_REST } else { W_LINE };
    c.track(27.0, 15.0, 10.5, 2.0, rgba(W_TRACK, 0.38));
    if ratio > 0.004 {
        c.arc(27.0, 15.0, 10.5, -PI * 0.5, -PI * 0.5 + TAU * ratio, 2.15, rgba(icon, 0.90));
    }
    c.circle(27.0, 15.0, 2.5, rgba(icon, 0.94));
    c.circle(27.0, 15.0, 1.05, W_PAPER);
    let paused = crate::tr!("已暂停", "Paused");
    let title = if title.trim().is_empty() { paused } else { title };
    let countdown = clock(f64::from(left));
    let countdown_w = c.text_w(&countdown, 13.2, W::Semibold);
    let title_w = (232.0 - 48.0 - countdown_w - 10.0).max(60.0);
    c.centered_text(48.0, 10.3, &c.fit(title, 11.6, W::Semibold, title_w), 11.6, W::Semibold, W_INK, H::Left);
    let sub = if rest {
        crate::tr!("起身，看看远处", "Stand up and look far away")
    } else {
        crate::tr!("只做眼前这一件事", "Just this one thing for now")
    };
    c.centered_text(48.0, 20.5, &c.fit(sub, 9.6, W::Regular, 142.0), 9.6, W::Regular, W_SUB, H::Left);
    c.centered_text(232.0, 10.4, &countdown, 13.2, W::Semibold, text_accent, H::Right);
    c.centered_text(232.0, 20.6, crate::tr!("本轮剩余", "Left in this round"), 9.3, W::Regular, W_SUB, H::Right);
}

fn warm_media(c: &Card, source: &str, title: &str, artist: &str, elapsed: Option<f64>, _duration: Option<f64>, artwork: Option<&egui::TextureHandle>) {
    let w = c.rect(0.0, 0.0, 292.0, 30.0).width() / c.s;
    // 真封面保持原色，居中裁切；占位只用暖纸色与陶土橙音符，不合成专辑色。
    let art = c.rect(10.0, 3.0, 24.0, 24.0);
    c.fill(10.0, 3.0, 24.0, 24.0, 7.5, W_COVER);
    if let Some(texture) = artwork {
        let [iw, ih] = texture.size();
        let iw = iw.max(1) as f32;
        let ih = ih.max(1) as f32;
        let uv = if iw > ih {
            let part = ih / iw;
            Rect::from_min_size(pos2((1.0 - part) * 0.5, 0.0), vec2(part, 1.0))
        } else {
            let part = iw / ih;
            Rect::from_min_size(pos2(0.0, (1.0 - part) * 0.5), vec2(1.0, part))
        };
        c.painter.add(egui::epaint::RectShape::filled(art, 7.5 * c.s, Color32::WHITE).with_texture(texture.id(), uv));
    } else {
        crate::paint::note(c, 22.0, 15.0, 12.0, rgba(W_ACCENT, 0.88));
    }
    c.stroke(10.0, 3.0, 24.0, 24.0, 7.5, 0.8, rgba(W_SUB, 0.28));
    let shown_title = if title.trim().is_empty() { crate::tr!("正在播放", "Now playing") } else { title };
    let elapsed_text = elapsed.map(clock).unwrap_or_default();
    let elapsed_w = if elapsed_text.is_empty() { 0.0 } else { c.text_w(&elapsed_text, 10.4, W::Semibold) };
    let reserve = if elapsed_w > 0.0 { elapsed_w + 10.0 } else { 0.0 };
    let title_w = (w - 44.0 - 14.0 - reserve).max(40.0);
    c.centered_text(44.0, 10.1, &c.fit(shown_title, 11.7, W::Semibold, title_w), 11.7, W::Semibold, W_INK, H::Left);
    if elapsed.is_some() {
        c.centered_text(w - 14.0, 10.2, &elapsed_text, 10.4, W::Semibold, W_ACCENT_DEEP, H::Right);
    }
    let secondary = if !artist.trim().is_empty() {
        artist.to_string()
    } else {
        let lower = source.to_ascii_lowercase();
        if lower.contains("cloudmusic") {
            crate::tr!("网易云音乐", "NetEase Cloud Music").to_string()
        } else if lower.contains("qqmusic") || lower.contains("tencent.qqmusic") {
            crate::tr!("QQ 音乐", "QQ Music").to_string()
        } else if lower.contains("kugou") {
            crate::tr!("酷狗音乐", "Kugou Music").to_string()
        } else if source.trim().is_empty() {
            crate::tr!("正在播放", "Now playing").to_string()
        } else {
            source.to_string()
        }
    };
    let sub_w = (w - 44.0 - 14.0 - reserve).max(40.0);
    c.centered_text(44.0, 20.3, &c.fit(&secondary, 9.7, W::Regular, sub_w), 9.7, W::Regular, W_SUB, H::Left);
    // 播放进度只走岛的外轮廓；卡片里不再重复第二条进度线。
}

fn warm_agent(c: &Card, title: &str, waiting: usize, submitting: bool, failed: bool, running: bool) {
    let (accent, status) = if failed {
        (W_DANGER, crate::tr!("操作未送达", "Not delivered"))
    } else if submitting {
        (W_OCHRE, crate::tr!("正在提交", "Sending"))
    } else if running {
        (W_ACCENT_DEEP, crate::tr!("正在运行", "Running"))
    } else if waiting > 1 {
        (W_ACCENT_DEEP, crate::tr!("多项待确认", "Decisions waiting"))
    } else {
        (W_ACCENT_DEEP, crate::tr!("等你确认", "Your turn"))
    };
    // 菱形潮标沿用原来的语义：等用户是暂停符，运行是一点；只换纸面上的颜色。
    let diamond = [pos2(28.0, 6.2), pos2(36.8, 15.0), pos2(28.0, 23.8), pos2(19.2, 15.0)];
    let screen = |point: Pos2| c.pos(point.x, point.y);
    let pts: Vec<Pos2> = diamond.iter().map(|p| screen(*p)).collect();
    // 潮标用中性的茶色描边，只有需要留意的点与文字带状态色。
    c.painter.add(egui::Shape::convex_polygon(pts, rgba(W_LINE, 0.09), Stroke::new(1.05 * c.s, rgba(W_LINE, 0.82))));
    if running && !failed && !submitting {
        c.circle(28.0, 15.0, 3.0, rgba(accent, 0.20));
        c.circle(28.0, 15.0, 1.5, rgba(accent, 0.96));
    } else {
        c.circle(28.0, 12.7, 1.15, rgba(accent, 0.96));
        c.circle(28.0, 17.3, 1.15, rgba(accent, 0.96));
    }
    if waiting > 0 && !failed && !submitting {
        c.circle(35.6, 8.2, 2.45, W_PAPER);
        c.circle(35.6, 8.2, 1.7, accent);
    }
    let status_w = c.text_w(status, 9.4, W::Semibold);
    let title_room = (320.0 - 48.0 - 14.0 - status_w - 10.0).max(80.0);
    c.centered_text(48.0, 10.0, &c.fit(title, 11.7, W::Semibold, title_room), 11.7, W::Semibold, W_INK, H::Left);
    c.centered_text(306.0, 10.4, status, 9.4, W::Semibold, accent, H::Right);
    let detail = if failed {
        crate::tr!("打开汐屿查看详情，或稍后再试", "Open the island for details, or try again later")
    } else if submitting {
        crate::tr!("你的选择正在送往任务", "Your answer is on its way")
    } else if running {
        crate::tr!("正在后台推进，有新进展会告诉你", "Working in the background; new progress will appear here")
    } else {
        crate::tr!("任务在等你点头，确认后继续", "The task continues when you confirm")
    };
    c.centered_text(48.0, 20.1, &c.fit(detail, 9.7, W::Regular, 258.0), 9.7, W::Regular, W_SUB, H::Left);
}

fn keep_warm_tone(color: Color32, _palette: &crate::skin_paint::Palette) -> Color32 {
    color
}

/// 在已缩放、已整体淡出的画布上画中心内容。透明度来自仲裁器，不在这里再猜。
pub(crate) fn draw_hero(c: &Card, signal: &Signal, alpha: f32, artwork: Option<&egui::TextureHandle>, tint: [f32; 3], time: f32, warm: bool) {
    if alpha <= 0.002 || !c.live { return; }
    let ctx = c.ui.ctx().clone();
    let layer = c.painter.layer_id();
    let from = if warm { crate::skin_paint::shape_count(&ctx, layer) } else { 0 };
    let c = c.faded(alpha);
    if warm {
        match signal {
            Signal::Focus { title, rest, remaining, total } => warm_focus(&c, title, *rest, *remaining as f32, *total as f32),
            Signal::Media { source, title, artist, elapsed, duration } => warm_media(&c, source, title, artist, *elapsed, *duration, artwork),
            Signal::Agent { title, waiting, submitting, failed, running } => warm_agent(&c, title, *waiting, *submitting, *failed, *running),
        }
        // 奶油字与状态色已经按暖纸算好；挡住后面的通用深色主题换色，不让它们再被加深或替换。
        crate::skin_paint::tone_since(&ctx, layer, from, keep_warm_tone);
        return;
    }
    match signal {
        Signal::Focus { title, rest, remaining, total } => focus(&c, title, *rest, *remaining as f32, *total as f32, time),
        Signal::Media { source, title, artist, elapsed, duration } => media(&c, source, title, artist, *elapsed, *duration, artwork, album_accent(tint)),
        Signal::Agent { title, waiting, submitting, failed, running } => agent(&c, title, *waiting, *submitting, *failed, *running, time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_keeps_short_breaks_compact() {
        assert_eq!(clock(25.0 * 60.0), "25:00");
        assert_eq!(clock(3_661.0), "1:01:01");
        assert_eq!(clock(-3.0), "00:00");
    }

    #[test]
    fn still_frame_is_dark_and_has_both_temperature_notes() {
        let mut saw_warm = false;
        let mut saw_cool = false;
        for xi in 0..64 {
            for yi in 0..24 {
                let color = ink(xi as f32 / 63.0, yi as f32 / 23.0, 0.0);
                assert!(color.r() < 130 && color.g() < 140 && color.b() < 165);
                saw_warm |= color.r() > color.b();
                saw_cool |= color.b() > color.r() + 25;
            }
        }
        assert!(saw_warm && saw_cool);
    }
}
