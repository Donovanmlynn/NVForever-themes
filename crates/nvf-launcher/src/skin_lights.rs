//! A try-out on this fork only, not part of any pull request: the light fixtures of a style, each at a brightness of
//! its own, and the two small films of the newer styles. A part with lamps is drawn as it looks unlit, and each lamp's
//! light is added to it, as bright as its curve says. The art and the curves are to go into a pull request on top of
//! #10888 once that is merged; this only shows them before.

use crate::skin_geometry::{nine_slice, Slice, SliceQuad};
use crate::theme_picture::Decoded;
use eframe::egui::{self, pos2, Color32, Context, Id, Mesh, Rect, Shape, TextureHandle, TextureId, TextureOptions, Ui};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

/// Twenty pictures a second.
const STEP: Duration = Duration::from_millis(50);
/// How long the lights take to begin, and to come to rest in the picture as it is, when the window loses the focus.
const EASE: f32 = 0.6;

#[derive(serde::Deserialize)]
struct Lamp {
    /// Its place in the part's picture and in the sheet of lights, in pixels: x, y, width, height, and x, y.
    at: [f32; 4],
    from: [f32; 2],
    /// A filament, which turns orange with less current. Neon keeps its colour.
    #[serde(default)]
    cool: bool,
    /// How bright it is at a time, in seconds; 1 is the picture as it is.
    level: Vec<[f32; 2]>,
}

/// A film on a part: its place in the part's picture, where its pictures begin in the sheet, the size of one, how many
/// pixels lie between them, how many stand in a row, how many there are and how many are shown in a second.
#[derive(serde::Deserialize)]
struct Film {
    at: [f32; 4],
    #[serde(default)]
    from: [f32; 2],
    size: [f32; 2],
    #[serde(default)]
    gap: f32,
    columns: u32,
    pictures: u32,
    /// Which picture comes when, once round; none is shown at a number past the last. Without it, one after the other.
    #[serde(default)]
    order: Vec<u16>,
    rate: f32,
    /// Shown the other way round.
    #[serde(default)]
    flip: bool,
    /// The part's least height in points at which there is room for it. Below that the part stays as it is.
    #[serde(default)]
    room: f32,
}

impl Film {
    /// Where the picture for `t` seconds is in the sheet.
    fn now(&self, t: f64) -> Option<[f32; 2]> {
        let step = (t.max(0.0) * f64::from(self.rate)) as u64;
        let i = match self.order.len() {
            0 => step % u64::from(self.pictures.max(1)),
            n => u64::from(self.order[(step % n as u64) as usize]),
        };
        let columns = u64::from(self.columns.max(1));
        let along = |i: u64, k: usize| self.from[k] + i as f32 * (self.size[k] + self.gap);
        (i < u64::from(self.pictures)).then(|| [along(i % columns, 0), along(i / columns, 1)])
    }
}

/// One picture that moves over a part: where it is in the sheet, how many pixels of the part's picture one of its own is,
/// and at each step where its middle is in the part's picture, how far it is turned to the right, in degrees, and how wide
/// and how high it is drawn (1 is its own size). Nothing: it is away.
#[derive(serde::Deserialize)]
struct Piece {
    from: [f32; 2],
    size: [f32; 2],
    scale: f32,
    #[serde(default)]
    flip: bool,
    rate: f32,
    path: Vec<Option<[f32; 5]>>,
}

#[derive(serde::Deserialize)]
struct Curves {
    #[serde(rename = "loop", default)]
    over: f32,
    #[serde(default)]
    lamps: Vec<Lamp>,
    #[serde(default)]
    films: Vec<Film>,
    /// Over the films, in their sheet.
    #[serde(default)]
    pieces: Vec<Piece>,
    /// The only film.
    film: Option<Film>,
}

/// One part's lights.
pub struct Lights {
    curves: Curves,
    pictures: Pictures,
}

enum Pictures {
    /// The whole part is one light.
    None,
    /// The part unlit, and the light of its lamps.
    Lamps(TextureHandle, TextureHandle),
    /// The film's pictures, and the part as it looks with it, where that is not the part's own picture.
    Film(TextureHandle, Option<TextureHandle>),
}

enum Files {
    None,
    Lamps(&'static [u8], &'static [u8]),
    /// The film's sheet and the part as it looks with it, where that is not the part's own picture; and the same for a
    /// light page, where that differs.
    Film((&'static [u8], Option<&'static [u8]>), Option<(&'static [u8], Option<&'static [u8]>)>),
}

type Source = (&'static str, &'static str, &'static str, Files);

macro_rules! lights {
    ($id:literal, $part:literal, $files:expr) => {
        ($id, $part, include_str!(concat!("../skins/", $id, "/lights/", $part, ".json")), $files)
    };
}
macro_rules! art {
    ($name:literal) => {
        include_bytes!(concat!("../skins/", $name, ".webp"))
    };
}

static ALL: [Source; 11] = [
    lights!("atomic", "top_bar_centre", Files::Lamps(art!("atomic/lights/top_bar_centre_unlit"), art!("atomic/lights/top_bar_centre_glow"))),
    lights!("dusk", "top_bar", Files::Lamps(art!("dusk/lights/top_bar_unlit"), art!("dusk/lights/top_bar_glow"))),
    lights!("dusk", "top_bar_centre", Files::Lamps(art!("dusk/lights/top_bar_centre_unlit"), art!("dusk/lights/top_bar_centre_glow"))),
    lights!("dusk", "bottom_bar_strip", Files::Lamps(art!("dusk/lights/bottom_bar_strip_unlit"), art!("dusk/lights/bottom_bar_strip_glow"))),
    lights!("dusk", "heading_ornament", Files::None),
    lights!("roman", "side_bar", Files::Film((art!("roman/lights/side_bar_fire"), Some(art!("roman/lights/side_bar_bowl"))), None)),
    lights!("frontier", "top_bar", Files::Film((art!("frontier/lights/top_bar_wheel"), None), None)),
    lights!("mutagen", "top_bar", Files::Film((art!("mutagen/lights/top_bar_film"), None), None)),
    lights!("mutagen", "content_frame", Files::Film(
        (art!("mutagen/lights/content_frame_film"), Some(art!("mutagen/lights/content_frame_bare"))),
        Some((art!("mutagen/lights/content_frame_film_light"), Some(art!("mutagen/lights/content_frame_bare_light")))),
    )),
    lights!("mutagen", "side_bar", Files::Film((art!("mutagen/lights/side_bar_film"), None), None)),
    lights!("mutagen", "bottom_bar", Files::Film((art!("mutagen/lights/bottom_bar_film"), Some(art!("mutagen/lights/bottom_bar_bare"))), None)),
];

thread_local! {
    /// The lights of the style that is worn, by the texture of their part.
    static LIT: RefCell<HashMap<TextureId, Rc<Lights>>> = RefCell::new(HashMap::new());
}

/// Before a style's pictures are uploaded.
pub fn clear() {
    LIT.with(|l| l.borrow_mut().clear());
}

/// A style's lights, read and coloured for one theme, before they are uploaded.
#[derive(Default)]
pub struct Read(Vec<(&'static str, Curves, Drawn)>);

enum Drawn {
    None,
    Lamps(Decoded, Decoded),
    Film(Decoded, Option<Decoded>),
}

/// Reads the lights of the style `id`, for a light page or a dark one. `paint` gives a picture of a part the theme's colours.
pub fn read(id: &str, light: bool, paint: impl Fn(&str, &mut Decoded)) -> Read {
    let get = |part: &str, bytes: &[u8]| {
        let mut d = crate::theme_picture::decode(bytes, 2048).ok()?;
        paint(part, &mut d);
        Some(d)
    };
    let one = |(_, part, json, files): &Source| {
        let mut curves = serde_json::from_str::<Curves>(json).ok()?;
        curves.films.extend(curves.film.take());
        let drawn = match files {
            Files::None => Drawn::None,
            Files::Lamps(unlit, glow) => Drawn::Lamps(get(part, unlit)?, get(part, glow)?),
            Files::Film(dark, pale) => {
                let (sheet, with) = if light { pale.as_ref().unwrap_or(dark) } else { dark };
                Drawn::Film(get(part, sheet)?, with.and_then(|with| get(part, with)))
            }
        };
        Some((*part, curves, drawn))
    };
    Read(ALL.iter().filter(|s| s.0 == id).filter_map(one).collect())
}

/// Uploads the lights of the part `part`, if `read` has any. `texture` is that part's picture.
pub fn load(part: &str, texture: TextureId, read: &mut Read, ctx: &Context) {
    let Some(at) = read.0.iter().position(|l| l.0 == part) else { return };
    let (part, curves, drawn) = read.0.swap_remove(at);
    let picture = |mut d: Decoded, name: &str, light: bool| {
        if light {
            // Colour without cover: egui adds it to what is there.
            d.rgba.iter_mut().skip(3).step_by(4).for_each(|cover| *cover = 0);
        }
        let image = egui::ColorImage::from_rgba_premultiplied([d.width as usize, d.height as usize], &d.rgba);
        ctx.load_texture(format!("lights-{part}-{name}"), image, TextureOptions::LINEAR)
    };
    let pictures = match drawn {
        Drawn::None => Pictures::None,
        Drawn::Lamps(unlit, glow) => Pictures::Lamps(picture(unlit, "unlit", false), picture(glow, "glow", true)),
        Drawn::Film(film, with) => Pictures::Film(picture(film, "film", false), with.map(|with| picture(with, "with", false))),
    };
    LIT.with(|l| l.borrow_mut().insert(texture, Rc::new(Lights { curves, pictures })));
}

/// A part's lights at one moment.
pub struct Playing {
    lights: Rc<Lights>,
    /// The time in seconds.
    t: f64,
    /// How far they are in play: 0 at rest, 1 in full play.
    play: f32,
}

/// The lights of the picture `texture` while they play. None: it has none, or they rest, and the picture is drawn as it
/// is. A film stands still where it is while the window has not the focus.
pub fn playing(ui: &Ui, texture: TextureId) -> Option<Playing> {
    let lights = LIT.with(|l| l.borrow().get(&texture).cloned())?;
    let ctx = ui.ctx();
    let still = std::env::var_os("NVF_LAUNCHER_SHOT").is_some();
    let on = !still && ctx.input(|i| i.viewport().focused == Some(true) && i.viewport().minimized != Some(true));
    let play = ctx.animate_bool_with_time(Id::unique("skin-lights"), on, EASE);
    if on {
        ctx.request_repaint_after(STEP);
    }
    let film = !lights.curves.films.is_empty() && !still;
    let t = ctx.input(|i| i.time);
    // The time that films have run: it goes on only while they do.
    let id = Id::unique("skin-films");
    let (mut last, mut run) = ctx.data(|d| d.get_temp::<(f64, f64)>(id)).unwrap_or((t, 0.0));
    if t > last {
        run += if on { (t - last).min(0.25) } else { 0.0 };
        last = t;
    }
    ctx.data_mut(|d| d.insert_temp(id, (last, run)));
    (play > 0.0 || film).then_some(Playing { lights, t: if film { run } else { t }, play })
}

/// The level on `curve` at `t` seconds of a loop that is `over` long.
fn level(curve: &[[f32; 2]], over: f32, t: f64) -> f32 {
    let t = t.rem_euclid(f64::from(over.max(0.1))) as f32;
    let next = curve.partition_point(|k| k[0] <= t);
    match (next.checked_sub(1).and_then(|i| curve.get(i)), curve.get(next)) {
        (Some(a), Some(b)) => a[1] + (b[1] - a[1]) * ((t - a[0]) / (b[0] - a[0]).max(1e-4)),
        (Some(k), None) | (None, Some(k)) => k[1],
        (None, None) => 1.0,
    }
}

/// The light's colour at a level up to 1, as egui multiplies the picture with it.
fn tint(level: f32, cool: bool) -> Color32 {
    let l = level.clamp(0.0, 1.0);
    let of = |v: f32| (v * 255.0).round() as u8;
    let [r, g, b] = if cool { [l, l * l.powf(0.42), l * l] } else { [l; 3] };
    Color32::from_rgba_premultiplied(of(r), of(g), of(b), 255)
}

impl Playing {
    /// The part with its lights, in place of its picture `texture` laid over `rect`. `draw` draws a picture of that size
    /// there, in a colour.
    pub fn over(&self, ui: &Ui, texture: TextureId, cut: &Slice, rect: Rect, draw: impl Fn(TextureId, Color32) -> Shape) -> Shape {
        let quads = nine_slice(rect, cut, ui.ctx().pixels_per_point());
        let films = &self.lights.curves.films;
        let Pictures::Film(sheet, with) = &self.lights.pictures else { return self.shape(texture, cut.size, &quads, draw) };
        if films.iter().any(|f| rect.height() < f.room) {
            return draw(texture, Color32::WHITE);
        }
        let ground = Ground { quads: &quads, size: cut.size, pixel: cut.points(1) };
        let mut mesh = Mesh::with_texture(sheet.id());
        for film in films {
            let Some(mut from) = film.now(self.t) else { continue };
            let mut cell = film.size;
            if film.flip {
                (from[0], cell[0]) = (from[0] + cell[0], -cell[0]);
            }
            if let Some((rect, uv)) = ground.laid(film.at, rect, from, cell, sheet.size_vec2()) {
                mesh.add_rect_with_uv(rect, uv, Color32::WHITE);
            }
        }
        for piece in &self.lights.curves.pieces {
            piece.put(self.t, &ground, sheet.size_vec2(), &mut mesh);
        }
        let part = draw(with.as_ref().map_or(texture, |with| with.id()), Color32::WHITE);
        Shape::Vec(vec![part, Shape::mesh(mesh)])
    }

    /// The same for the pieces `quads` of a picture of `size` pixels.
    pub fn shape(&self, texture: TextureId, size: [u32; 2], quads: &[SliceQuad], draw: impl Fn(TextureId, Color32) -> Shape) -> Shape {
        let Lights { curves, pictures } = &*self.lights;
        let at = |l: &Lamp| (1.0 + (level(&l.level, curves.over, self.t) - 1.0) * self.play).max(0.0);
        let Pictures::Lamps(unlit, glow) = pictures else {
            // One light: the picture thinner, or once more on itself.
            let l = curves.lamps.first().map_or(1.0, at);
            let v = |l: f32| (l.clamp(0.0, 1.0) * 255.0).round() as u8;
            let (less, more) = (v(l), v(l - 1.0));
            let mut all = vec![draw(texture, Color32::from_rgba_premultiplied(less, less, less, less))];
            if more > 0 {
                all.push(draw(texture, Color32::from_rgba_premultiplied(more, more, more, 0)));
            }
            return Shape::Vec(all);
        };
        let mut light = Mesh::with_texture(glow.id());
        for lamp in &curves.lamps {
            let l = at(lamp);
            for (rect, uv) in pieces(quads, size, lamp.at, lamp.from, [lamp.at[2], lamp.at[3]], glow.size_vec2()) {
                light.add_rect_with_uv(rect, uv, tint(l, lamp.cool));
                if l > 1.0 {
                    light.add_rect_with_uv(rect, uv, tint(l - 1.0, false));
                }
            }
        }
        Shape::Vec(vec![draw(unlit.id(), Color32::WHITE), Shape::mesh(light)])
    }
}

/// Where the place `at` (x, y, width, height) of a picture of `size` pixels is, whose pieces `quads` are drawn, and what is
/// shown there of a sheet: from `from` on, as much as `cell` says.
fn pieces(quads: &[SliceQuad], size: [u32; 2], at: [f32; 4], from: [f32; 2], cell: [f32; 2], sheet: egui::Vec2) -> Vec<(Rect, Rect)> {
    let (wide, high, [x, y, w, h]) = (size[0].max(1) as f32, size[1].max(1) as f32, at);
    let mut out = Vec::new();
    for q in quads {
        // What this piece shows of the picture, in pixels, and what of that the place has.
        let shows = Rect::from_min_max(pos2(q.uv.min.x * wide, q.uv.min.y * high), pos2(q.uv.max.x * wide, q.uv.max.y * high));
        let part = shows.intersect(Rect::from_min_max(pos2(x, y), pos2(x + w, y + h)));
        if !part.is_positive() {
            continue;
        }
        let along = |v: f32, a: f32, b: f32, to: f32, end: f32| to + (end - to) * ((v - a) / (b - a));
        let put = |p: egui::Pos2| pos2(along(p.x, shows.min.x, shows.max.x, q.rect.min.x, q.rect.max.x), along(p.y, shows.min.y, shows.max.y, q.rect.min.y, q.rect.max.y));
        let uv = |p: egui::Pos2| pos2(((p.x - x) / w * cell[0] + from[0]) / sheet.x, ((p.y - y) / h * cell[1] + from[1]) / sheet.y);
        out.push((Rect::from_min_max(put(part.min), put(part.max)), Rect::from_min_max(uv(part.min), uv(part.max))));
    }
    out
}

/// A part as it is drawn: the pieces of its picture of `size` pixels, and how many points one pixel is.
struct Ground<'a> {
    quads: &'a [SliceQuad],
    size: [u32; 2],
    pixel: f32,
}

impl Ground<'_> {
    /// Where the pixel `x`, `y` of the picture is.
    fn at(&self, x: f32, y: f32) -> Option<egui::Pos2> {
        let (wide, high) = (self.size[0].max(1) as f32, self.size[1].max(1) as f32);
        let q = self.quads.iter().find(|q| q.uv.contains(pos2((x + 0.5) / wide, (y + 0.5) / high)))?;
        let along = |v: f32, uv: [f32; 2], to: [f32; 2]| to[0] + (v - uv[0]) * (to[1] - to[0]) / (uv[1] - uv[0]);
        Some(pos2(along(x / wide, [q.uv.min.x, q.uv.max.x], [q.rect.min.x, q.rect.max.x]), along(y / high, [q.uv.min.y, q.uv.max.y], [q.rect.min.y, q.rect.max.y])))
    }

    /// Where a film is whose place in the picture is `at`, and what it shows of its sheet. The piece of the part in which it
    /// begins says where; it may go on past that piece, up to the end of the part's `rect`.
    fn laid(&self, at: [f32; 4], rect: Rect, from: [f32; 2], cell: [f32; 2], sheet: egui::Vec2) -> Option<(Rect, Rect)> {
        let [x, y, w, h] = at;
        let whole = Rect::from_min_size(self.at(x, y)?, egui::vec2(w * self.pixel, h * self.pixel));
        let seen = whole.intersect(rect);
        if !seen.is_positive() {
            return None;
        }
        let uv = |p: egui::Pos2| pos2(((p.x - whole.min.x) / whole.width() * cell[0] + from[0]) / sheet.x, ((p.y - whole.min.y) / whole.height() * cell[1] + from[1]) / sheet.y);
        Some((seen, Rect::from_min_max(uv(seen.min), uv(seen.max))))
    }
}

impl Piece {
    /// Adds it to `mesh` as it is at `t` seconds. It lies on the ground where its way begins.
    fn put(&self, t: f64, ground: &Ground, sheet: egui::Vec2, mesh: &mut Mesh) {
        let step = (t.max(0.0) * f64::from(self.rate)) as usize;
        let now = self.path.get(step % self.path.len().max(1)).copied().flatten();
        let (Some([x, y, turn, wide, high]), Some([x0, y0, ..])) = (now, self.path.iter().copied().flatten().next()) else { return };
        let Some(from) = ground.at(x0, y0) else { return };
        let middle = pos2(from.x + (x - x0) * ground.pixel, from.y + (y - y0) * ground.pixel);
        let one = self.scale * ground.pixel;
        let (sin, cos) = turn.to_radians().sin_cos();
        let first = mesh.vertices.len() as u32;
        for [across, down] in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
            let off = [(across - 0.5) * self.size[0] * wide * one, (down - 0.5) * self.size[1] * high * one];
            let u = if self.flip { 1.0 - across } else { across };
            let pos = pos2(middle.x + off[0] * cos - off[1] * sin, middle.y + off[0] * sin + off[1] * cos);
            let uv = pos2((self.from[0] + u * self.size[0]) / sheet.x, (self.from[1] + down * self.size[1]) / sheet.y);
            mesh.vertices.push(egui::epaint::Vertex { pos, uv, color: Color32::WHITE });
        }
        mesh.add_triangle(first, first + 1, first + 2);
        mesh.add_triangle(first, first + 2, first + 3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_goes_straight_from_point_to_point_and_round() {
        let curve = [[0.0, 1.0], [1.0, 0.0], [2.0, 0.5], [4.0, 1.0]];
        for (t, want) in [(0.0, 1.0), (0.5, 0.5), (1.0, 0.0), (1.5, 0.25), (3.0, 0.75), (4.0, 1.0), (4.5, 0.5), (400_000.5, 0.5)] {
            assert!((level(&curve, 4.0, t) - want).abs() < 0.01, "{t}: {}", level(&curve, 4.0, t));
        }
        assert_eq!(level(&[], 4.0, 1.0), 1.0);
    }

    #[test]
    fn every_curve_is_read_and_never_dips_more_than_twice_a_second() {
        for (id, part, json, _) in &ALL {
            let c: Curves = serde_json::from_str(json).unwrap_or_else(|e| panic!("{id} {part}: {e}"));
            let films: Vec<&Film> = c.films.iter().chain(&c.film).collect();
            for film in &films {
                assert!(film.rate <= 20.0 && film.pictures > 0 && film.columns > 0, "{id} {part}");
            }
            if !films.is_empty() {
                continue;
            }
            assert!(!c.lamps.is_empty() && c.over > 1.0, "{id} {part}");
            for (i, lamp) in c.lamps.iter().enumerate() {
                assert!(lamp.level.windows(2).all(|w| w[0][0] < w[1][0]), "{id} {part} {i}: in order");
                assert!(lamp.level.iter().all(|k| (0.0..=2.0).contains(&k[1])), "{id} {part} {i}: 0 to 2");
                // A dip: a tenth down from the last height, and a tenth up again.
                let (mut high, mut low, mut down, mut dips) = (0.0f32, 9.0f32, false, Vec::new());
                for step in 0..(c.over * 200.0) as usize {
                    let (t, l) = (step as f64 / 100.0, level(&lamp.level, c.over, step as f64 / 100.0));
                    if !down {
                        high = high.max(l);
                        (down, low) = (l < high - 0.1 * high.max(1.0), l);
                    } else {
                        low = low.min(l);
                        if l > low + 0.1 * high.max(1.0) {
                            dips.push(t);
                            (down, high) = (false, l);
                        }
                    }
                }
                let most = dips.iter().map(|from| dips.iter().filter(|t| (*from..*from + 1.0).contains(*t)).count()).max().unwrap_or(0);
                assert!(most <= 2, "{id} {part} {i}: {most} dips in a second");
            }
        }
    }

    /// It begins in the upper right corner's piece, reaches past it, and is cut off at the part's end.
    #[test]
    fn a_film_goes_on_past_the_piece_it_begins_in() {
        let quad = |r: [f32; 4], u: [f32; 4]| SliceQuad { rect: Rect::from_min_max(pos2(r[0], r[1]), pos2(r[2], r[3])), uv: Rect::from_min_max(pos2(u[0], u[1]), pos2(u[2], u[3])) };
        let quads = [quad([0.0, 0.0, 150.0, 40.0], [0.0, 0.0, 0.5, 0.4]), quad([150.0, 0.0, 200.0, 40.0], [0.5, 0.0, 1.0, 0.4]), quad([150.0, 40.0, 200.0, 90.0], [0.5, 0.4, 1.0, 1.0])];
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 90.0));
        let ground = Ground { quads: &quads, size: [100, 100], pixel: 1.0 };
        let (seen, uv) = ground.laid([60.0, 20.0, 10.0, 140.0], rect, [0.0, 0.0], [10.0, 140.0], egui::vec2(20.0, 140.0)).unwrap();
        assert_eq!(seen, Rect::from_min_max(pos2(160.0, 20.0), pos2(170.0, 90.0)));
        assert!((uv.min - pos2(0.0, 0.0)).length() < 1e-5 && (uv.max - pos2(0.5, 0.5)).length() < 1e-5, "{uv:?}");
        assert_eq!(ground.laid([60.0, 120.0, 10.0, 10.0], rect, [0.0, 0.0], [10.0, 10.0], egui::vec2(20.0, 20.0)), None);
        // A thin edge drawn on whole pixels of the screen is a little too wide or too narrow: that says nothing about the film.
        let quads = [quad([0.0, 0.0, 200.0, 7.0], [0.0, 0.0, 1.0, 0.08])];
        let (seen, _) = Ground { quads: &quads, size: [100, 100], pixel: 1.0 }.laid([10.0, 0.0, 10.0, 90.0], rect, [0.0, 0.0], [10.0, 90.0], egui::vec2(10.0, 90.0)).unwrap();
        assert_eq!(seen.height(), 90.0);
    }

    #[test]
    fn a_piece_goes_its_way_and_turns() {
        let quads = [SliceQuad { rect: Rect::from_min_max(pos2(100.0, 0.0), pos2(200.0, 50.0)), uv: Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)) }];
        let piece = |path| Piece { from: [10.0, 0.0], size: [10.0, 20.0], scale: 1.0, flip: false, rate: 20.0, path };
        let p = piece(vec![Some([20.0, 40.0, 0.0, 1.0, 1.0]), Some([20.0, 140.0, 90.0, 1.0, 1.0]), None]);
        let at = |t: f64| {
            let mut mesh = Mesh::default();
            p.put(t, &Ground { quads: &quads, size: [200, 100], pixel: 0.5 }, egui::vec2(40.0, 20.0), &mut mesh);
            mesh.vertices
        };
        let near = |a: egui::Pos2, x: f32, y: f32| assert!((a - pos2(x, y)).length() < 1e-3, "{a:?} for {x}, {y}");
        // The part is drawn half as large as its picture: ten by twenty pixels are five by ten points.
        let v = at(0.01);
        near(v[0].pos, 107.5, 15.0);
        near(v[2].pos, 112.5, 25.0);
        near(v[0].uv, 0.25, 0.0);
        near(v[2].uv, 0.5, 1.0);
        // A step later it lies on its side, and further down than the part's picture reaches.
        let v = at(0.06);
        near(v[0].pos, 115.0, 67.5);
        near(v[2].pos, 105.0, 72.5);
        assert!(at(0.11).is_empty() && at(0.16).len() == 4 && Mesh::default().vertices.is_empty());
        piece(Vec::new()).put(1.0, &Ground { quads: &quads, size: [200, 100], pixel: 0.5 }, egui::vec2(40.0, 20.0), &mut Mesh::default());
    }

    #[test]
    fn a_film_follows_its_order_and_leaves_gaps() {
        let film = |order: Vec<u16>| Film { at: [0.0; 4], from: [10.0, 20.0], size: [30.0, 40.0], gap: 4.0, columns: 2, pictures: 5, order, rate: 20.0, flip: false, room: 0.0 };
        let f = film(vec![0, 3, 9]);
        assert_eq!([0.0, 0.05, 0.1, 0.15].map(|t| f.now(t + 0.01)), [Some([10.0, 20.0]), Some([44.0, 64.0]), None, Some([10.0, 20.0])]);
        assert_eq!(film(Vec::new()).now(0.21), Some([10.0, 108.0]), "the fifth");
    }

    /// At level 1 the lights and the unlit part are the picture again; here: the light lies on its lamp.
    #[test]
    fn a_light_lies_on_its_lamp_in_every_piece() {
        let ctx = Context::default();
        let image = |w: usize, h: usize| egui::ColorImage::filled([w, h], Color32::WHITE);
        let [part, unlit, glow] = [("part", 100, 40), ("unlit", 100, 40), ("glow", 32, 16)].map(|(n, w, h)| ctx.load_texture(n, image(w, h), TextureOptions::LINEAR));
        let lamp = Lamp { at: [80.0, 10.0, 16.0, 16.0], from: [16.0, 0.0], cool: true, level: vec![[0.0, 1.5]] };
        let lights = Lights { curves: Curves { over: 2.0, lamps: vec![lamp], films: Vec::new(), pieces: Vec::new(), film: None }, pictures: Pictures::Lamps(unlit, glow) };
        let now = Playing { lights: Rc::new(lights), t: 0.0, play: 1.0 };
        // The right end of a part twice as wide as its picture and half as high.
        let quad = |x0: f32, x1: f32, u0: f32, u1: f32| SliceQuad { rect: Rect::from_min_max(pos2(x0, 0.0), pos2(x1, 20.0)), uv: Rect::from_min_max(pos2(u0, 0.0), pos2(u1, 1.0)) };
        let quads = [quad(0.0, 170.0, 0.0, 0.7), quad(170.0, 200.0, 0.7, 1.0)];
        let draw = |id: TextureId, tint: Color32| {
            let mut mesh = Mesh::with_texture(id);
            quads.iter().for_each(|q| mesh.add_rect_with_uv(q.rect, q.uv, tint));
            Shape::mesh(mesh)
        };
        let Shape::Vec(all) = now.shape(part.id(), [100, 40], &quads, draw) else { panic!("two pictures") };
        let [Shape::Mesh(ground), Shape::Mesh(light)] = &all[..] else { panic!("the part and its light: {all:?}") };
        assert_eq!(ground.vertices.len(), 8);
        assert_eq!(light.vertices.len(), 8, "once as it is and once for what it is brighter");
        let (first, last) = (light.vertices[0], light.vertices[3]);
        assert!((first.pos - pos2(180.0, 5.0)).length() < 0.01 && (last.pos - pos2(196.0, 13.0)).length() < 0.01, "{first:?} {last:?}");
        assert!((first.uv - pos2(0.5, 0.0)).length() < 0.01 && (last.uv - pos2(1.0, 1.0)).length() < 0.01, "{first:?} {last:?}");
        assert_eq!((first.color, light.vertices[4].color), (Color32::WHITE, Color32::from_rgb(128, 128, 128)));
        assert_eq!(tint(0.5, false), Color32::from_rgb(128, 128, 128));
        assert!(tint(0.5, true).g() < 100 && tint(0.5, true).b() < 70, "a filament turns orange");
    }
}
