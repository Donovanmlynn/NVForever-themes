//! The window's frame, which the launcher draws itself (docs/design/launcher.md, "The window's frame")
//! [design: #ISSUE]. The window opens without the system's title bar and border (`main.rs`), so the top bar
//! does their work: three buttons at its right end, its empty part moves the window, a double click there
//! fills the screen, and the window's edges resize it. The system still does the moving and the resizing, so
//! a window dragged to the side of the screen should snap there as before [hypothesis].

use crate::motion;
use crate::theme::{self, Kind};
use eframe::egui::viewport::ResizeDirection;
use eframe::egui::{self, pos2, vec2, Color32, CursorIcon, Event, Id, LayerId, Modifiers, Order, PointerButton, Pos2, RawInput, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2, ViewportCommand};

/// Whether the launcher draws the frame. macOS keeps its own: winit cannot resize a window without one there
/// [documented: winit 0.30.13, `Window::drag_resize_window`].
pub const OWN: bool = !cfg!(target_os = "macos");

/// One of the window's buttons.
pub const BUTTON: Vec2 = vec2(32.0, 26.0);
const GAP: f32 = 4.0;
/// Half of the sign on a button.
const SIGN: f32 = 5.0;
/// How far in from the window's edge the mouse takes hold of it, and how long a corner is.
const EDGE: f32 = 5.0;
const CORNER: f32 = 10.0;
/// Where egui's memory notes that the system has the mouse, and what on the bar keeps a pull to itself.
const HANDED_OVER: &str = "window-handed-over";
const KEPT: &str = "window-bar-kept";

/// What a button of the window does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Act {
    Minimise,
    Maximise,
    Close,
}

/// Whether the window fills its screen. Then it has no edges to pull.
fn fills(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized == Some(true) || i.viewport().fullscreen == Some(true))
}

/// `at` as a place to press. An open dialog keeps the mouse from everything under it, but not from the
/// window's frame: there the place lies over the dialog's dark ground, unless the dialog itself is on it.
fn place(ui: &Ui, id: Id, at: Rect, sense: Sense) -> Response {
    let dialog = ui.ctx().memory(|m| m.top_modal_layer().map(|layer| m.area_rect(layer.id)));
    if dialog.is_none_or(|on| on.is_some_and(|on| on.intersects(at))) {
        return ui.interact(at, id, sense);
    }
    let over = LayerId::new(Order::Tooltip, Id::unique("window-frame"));
    Ui::new(ui.ctx().clone(), id.with("over"), UiBuilder::new().layer_id(over).max_rect(at)).interact(at, id, sense)
}

/// Lets the system move or resize the window until the player lets go of the mouse.
fn hand_over(ctx: &egui::Context, command: ViewportCommand) {
    ctx.send_viewport_cmd(command);
    ctx.data_mut(|d| d.insert_temp(Id::unique(HANDED_OVER), true));
}

/// Before egui reads `input`: a pull that the system took over is done for it, and the mouse is gone. A window
/// manager on Linux keeps the end of such a pull to itself. egui then waited for it and missed the next click
/// [observed: 2026-12-31, X11 with openbox].
pub fn let_go(ctx: &egui::Context, input: &mut RawInput) {
    if ctx.data_mut(|d| d.remove_temp::<bool>(Id::unique(HANDED_OVER))).is_some() {
        let pos = ctx.input(|i| i.pointer.interact_pos()).unwrap_or_default();
        let up = Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE };
        input.events.splice(0..0, [up, Event::PointerGone]);
    }
}

/// Makes the bar whose content `ui` is what the window is moved by. What is drawn after this lies on it.
pub fn grip(ui: &Ui) {
    if !OWN {
        return;
    }
    let (ctx, bar) = (ui.ctx(), place(ui, Id::unique("window-grip"), ui.clip_rect(), Sense::CLICK | Sense::DRAG));
    if bar.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!fills(ctx)));
    } else if bar.drag_started_by(PointerButton::Primary) {
        let kept: Option<Rect> = ctx.data(|d| d.get_temp(Id::unique(KEPT)));
        let from = ctx.input(|i| i.pointer.press_origin());
        if !kept.zip(from).is_some_and(|(kept, from)| kept.contains(from)) {
            hand_over(ctx, ViewportCommand::StartDrag);
        }
    }
}

/// Makes a pull that begins on what stands in the bar's `row` do nothing. The theme dropdown there takes only clicks,
/// and egui gives the pull to the bar under it. The row is as high as the bar: over the buttons that is still the bar.
pub fn keep(ui: &Ui, row: Rect) {
    let at = Rect::from_center_size(row.center(), vec2(row.width(), BUTTON.y));
    ui.data_mut(|d| d.insert_temp(Id::unique(KEPT), at));
}

/// The window's buttons, at the right end of a row that is laid out from there.
pub fn buttons(ui: &mut Ui) {
    if !OWN {
        return;
    }
    let (full, between) = (fills(ui.ctx()), ui.spacing().item_spacing.x);
    ui.spacing_mut().item_spacing.x = GAP;
    for act in [Act::Close, Act::Maximise, Act::Minimise] {
        if button(ui, act, full).clicked() {
            // Close asks as the system's button did: a running install or benchmark holds it (`App::ui`).
            ui.ctx().send_viewport_cmd(match act {
                Act::Minimise => ViewportCommand::Minimized(true),
                Act::Maximise => ViewportCommand::Maximized(!full),
                Act::Close => ViewportCommand::Close,
            });
        }
    }
    ui.spacing_mut().item_spacing.x = between;
    ui.add_space(between - GAP);
}

/// A button that paints itself, dressed as a regular one: in the pictures of the style or the player's theme,
/// else as egui draws a button.
fn button(ui: &mut Ui, act: Act, full: bool) -> Response {
    let (rect, bar, p) = (ui.allocate_exact_size(BUTTON, Sense::hover()).0, ui.clip_rect(), theme::p());
    // On a full screen the mouse stops at its edge, so a button reaches up there, and Close into the corner.
    let mut at = rect;
    if full {
        at.min.y = bar.top();
        at.max.x = if act == Act::Close { bar.right() } else { at.max.x };
    }
    // A pull is the button's as well: under a button that only takes clicks it would move the window.
    let r = place(ui, Id::unique(("window-button", act)), at, Sense::click_and_drag());
    let (plate, ink) = theme::label_on(ui, Kind::Regular, false, [(p.button, p.text); 2]);
    let m = motion::of(ui, &r, false);
    let drawn = rect.expand(m.reach(ui.pixels_per_point()));
    if !theme::paint_look(ui, Kind::Regular, drawn, &r, m, plate, ink) {
        // egui draws one that has the keyboard's focus as if it were pressed.
        let w = &ui.visuals().widgets;
        let [rest, lit, down] = [&w.inactive, &w.hovered, &w.active].map(|v| [v.weak_bg_fill, v.bg_stroke.color]);
        let now = |i: usize| if r.has_focus() { down[i] } else { rest[i].lerp_to_gamma(lit[i], m.lit).lerp_to_gamma(down[i], m.sunk) };
        ui.painter().rect(drawn, w.inactive.corner_radius, now(0), Stroke::new(1.0, now(1)), StrokeKind::Inside);
    }
    sign(ui, act, full, rect.center(), ink);
    r.on_hover_text(match act {
        Act::Minimise => "Minimise",
        Act::Maximise if full => "Restore",
        Act::Maximise => "Maximise",
        Act::Close => "Close",
    })
}

/// The sign on a button, round `c`.
fn sign(ui: &Ui, act: Act, full: bool, c: Pos2, ink: Color32) {
    let (p, line, s) = (ui.painter(), Stroke::new(1.5, ink), SIGN);
    let at = |x: f32, y: f32| c + vec2(x, y);
    match act {
        Act::Minimise => {
            p.line_segment([at(-s, 0.0), at(s, 0.0)], line);
        }
        Act::Maximise => {
            // While it fills the screen: this window and one behind it.
            let back = if full { 2.5 } else { 0.0 };
            p.rect_stroke(Rect::from_min_max(at(-s, back - s), at(s - back, s)), 0.0, line, StrokeKind::Middle);
            if full {
                p.add(Shape::line(vec![at(back - s, 0.0 - s), at(s, 0.0 - s), at(s, s - back)], line));
            }
        }
        Act::Close => {
            p.line_segment([at(-s, -s), at(s, s)], line);
            p.line_segment([at(-s, s), at(s, -s)], line);
        }
    }
}

/// The edges and corners of the window `w`, each with the way it resizes. The corners lie on the edges.
fn zones(w: Rect) -> [(Rect, ResizeDirection, CursorIcon); 8] {
    use CursorIcon::{ResizeHorizontal, ResizeNeSw, ResizeNwSe, ResizeVertical};
    use ResizeDirection::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West};
    let (l, t, r, b) = (w.left(), w.top(), w.right(), w.bottom());
    let of = |x: [f32; 2], y: [f32; 2]| Rect::from_min_max(pos2(x[0], y[0]), pos2(x[1], y[1]));
    let (left, right, top, bottom) = ([l, l + CORNER], [r - CORNER, r], [t, t + CORNER], [b - CORNER, b]);
    [
        (of([l, r], [t, t + EDGE]), North, ResizeVertical),
        (of([l, r], [b - EDGE, b]), South, ResizeVertical),
        (of([l, l + EDGE], [t, b]), West, ResizeHorizontal),
        (of([r - EDGE, r], [t, b]), East, ResizeHorizontal),
        (of(left, top), NorthWest, ResizeNwSe),
        (of(right, top), NorthEast, ResizeNeSw),
        (of(left, bottom), SouthWest, ResizeNeSw),
        (of(right, bottom), SouthEast, ResizeNwSe),
    ]
}

/// The window's edges, which resize it, and a line round it, by which it stands out from what is behind it. A
/// style's pictures end in an edge of their own. After the panels, since it lies on them.
pub fn edges(ui: &Ui) {
    let (ctx, window) = (ui.ctx(), ui.ctx().content_rect());
    if !OWN || fills(ctx) {
        return;
    }
    if crate::skin::worn(ui).is_none() {
        ui.painter().rect_stroke(window, 0.0, Stroke::new(1.0, theme::p().line), StrokeKind::Inside);
    }
    for (i, (at, way, cursor)) in zones(window).into_iter().enumerate() {
        let r = place(ui, Id::unique(("window-edge", i)), at, Sense::DRAG).on_hover_and_drag_cursor(cursor);
        if r.drag_started_by(PointerButton::Primary) {
            hand_over(ctx, ViewportCommand::BeginResize(way));
        }
    }
}

// Without a frame of its own there is nothing to test.
#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;
    use crate::skin::{self, tests as skins};
    use eframe::egui::{Align, Frame, Layout, Margin, Modal, Panel, ViewportId};

    const WINDOW: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 700.0));

    /// The launcher's window as far as its frame goes: the top bar, the edges and a dialog of a size.
    struct Window {
        ctx: egui::Context,
        time: f64,
        full: bool,
        dialog: Option<Vec2>,
        /// Whether a click beside the dialog closed it.
        closed: bool,
    }

    impl Window {
        fn new(full: bool, dialog: Option<Vec2>) -> Window {
            theme::set_palette(theme::builtin("mojave").palette);
            let mut w = Window { ctx: egui::Context::default(), time: 0.0, full, dialog, closed: false };
            theme::apply(&w.ctx);
            // A dialog finds its size and its place first.
            (0..4).for_each(|_| assert!(w.frame(vec![]).is_empty()));
            w
        }

        /// One frame with `events`: what the launcher asks of the window. egui itself tells it the theme.
        fn frame(&mut self, events: Vec<Event>) -> Vec<ViewportCommand> {
            self.time += 1.0 / 60.0;
            let mut raw = RawInput { screen_rect: Some(WINDOW), time: Some(self.time), focused: true, events, ..Default::default() };
            raw.viewports.entry(ViewportId::ROOT).or_default().maximized = Some(self.full);
            let_go(&self.ctx, &mut raw);
            let (dialog, mut closed) = (self.dialog, false);
            let mut out = self.ctx.run_ui(raw, |ui| {
                let bar = Panel::top("bar").exact_size(64.0).frame(Frame::new().inner_margin(Margin::symmetric(12, 3)));
                bar.show(ui, |ui| {
                    grip(ui);
                    let row = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        buttons(ui);
                        // In place of the theme dropdown.
                        ui.allocate_exact_size(vec2(150.0, 26.0), Sense::CLICK);
                    });
                    keep(ui, row.response.rect);
                });
                edges(ui);
                if let Some(size) = dialog {
                    closed |= Modal::new(Id::unique("dialog")).show(ui.ctx(), |ui| ui.set_min_size(size)).should_close();
                }
            });
            self.closed |= closed;
            out.textures_delta.clear();
            let asked = out.viewport_output.remove(&ViewportId::ROOT).expect("the window").commands;
            asked.into_iter().filter(|c| !matches!(c, ViewportCommand::SetTheme(_))).collect()
        }

        /// Presses the mouse at `from` and pulls it to `to`.
        fn hold(&mut self, from: Pos2, to: Pos2) -> Vec<ViewportCommand> {
            let steps = [Event::PointerMoved(from), press(from, true), Event::PointerMoved(to)];
            steps.into_iter().flat_map(|event| self.frame(vec![event])).collect()
        }

        /// The same, and lets go there.
        fn pull(&mut self, from: Pos2, to: Pos2) -> Vec<ViewportCommand> {
            let mut asked = self.hold(from, to);
            asked.extend(self.frame(vec![press(to, false)]));
            asked
        }

        fn click(&mut self, at: Pos2) -> Vec<ViewportCommand> {
            // Long after the click before, so that the two are not one double click.
            self.time += 1.0;
            self.pull(at, at)
        }

        fn button(&self, act: Act) -> Rect {
            self.ctx.read_response(Id::unique(("window-button", act))).expect("it is drawn").rect
        }
    }

    const ACTS: [Act; 3] = [Act::Minimise, Act::Maximise, Act::Close];

    fn press(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn the_buttons_do_what_the_systems_did() {
        use ViewportCommand::{Close, Maximized, Minimized};
        for (full, want) in [(false, [Minimized(true), Maximized(true), Close]), (true, [Minimized(true), Maximized(false), Close])] {
            let mut w = Window::new(full, None);
            for (act, want) in ACTS.into_iter().zip(want) {
                let at = w.button(act).center();
                assert_eq!(w.click(at), [want], "{act:?}, filling the screen: {full}");
            }
        }
    }

    #[test]
    fn the_buttons_stand_beside_each_other_at_the_end_of_the_bar() {
        let w = Window::new(false, None);
        let [minimise, maximise, close] = ACTS.map(|act| w.button(act));
        assert_eq!([minimise, maximise, close].map(|r| r.size()), [BUTTON; 3]);
        assert_eq!((close.right(), close.left() - maximise.right(), maximise.left() - minimise.right()), (988.0, GAP, GAP));
    }

    #[test]
    fn pulling_away_from_a_button_does_nothing() {
        let mut w = Window::new(false, None);
        for act in ACTS {
            let at = w.button(act).center();
            assert_eq!(w.pull(at, pos2(500.0, 300.0)), [], "{act:?}");
        }
    }

    #[test]
    fn pulling_on_what_stands_in_the_bar_does_nothing() {
        let mut w = Window::new(false, None);
        let dropdown = pos2(w.button(Act::Minimise).left() - 80.0, 32.0);
        assert_eq!(w.pull(dropdown, pos2(500.0, 300.0)), []);
        assert_eq!(w.click(dropdown), []);
        // Over it and beside it the bar still moves the window.
        for from in [dropdown - vec2(0.0, 22.0), dropdown - vec2(120.0, 0.0)] {
            assert_eq!(w.pull(from, from + vec2(60.0, 20.0)), [ViewportCommand::StartDrag], "{from:?}");
        }
    }

    #[test]
    fn the_bar_moves_the_window_and_a_double_click_fills_the_screen() {
        for full in [false, true] {
            let (mut w, bar) = (Window::new(full, None), pos2(400.0, 30.0));
            assert_eq!(w.pull(bar, pos2(460.0, 50.0)), [ViewportCommand::StartDrag]);
            assert_eq!(w.click(bar), [], "one click does nothing");
            assert_eq!(w.pull(bar, bar), [ViewportCommand::Maximized(!full)], "right after it another");
            assert_eq!(w.pull(pos2(400.0, 300.0), pos2(460.0, 320.0)), [], "the page does not move it");
        }
    }

    #[test]
    fn a_click_counts_after_a_pull_whose_end_the_system_kept() {
        let mut w = Window::new(false, None);
        let at = w.button(Act::Maximise).center();
        for (from, want) in [(pos2(400.0, 30.0), ViewportCommand::StartDrag), (pos2(2.0, 400.0), ViewportCommand::BeginResize(ResizeDirection::West))] {
            assert_eq!(w.hold(from, from + vec2(60.0, 20.0)), [want]);
            // The system has the mouse now, so it is on nothing here, and the window never hears of the button.
            (0..2).for_each(|_| assert!(w.frame(vec![]).is_empty()));
            assert!(!w.ctx.read_response(Id::unique("window-grip")).expect("it is there").hovered());
            assert_eq!(w.click(at), [ViewportCommand::Maximized(true)], "after a pull from {from:?}");
        }
    }

    #[test]
    fn every_edge_and_corner_resizes_its_own_way() {
        let zones = zones(WINDOW);
        for (at, way, _) in zones {
            assert!(WINDOW.contains_rect(at), "{way:?}");
            // The middle of an edge, and the very end of a corner.
            let corner = at.width() == at.height();
            let end = |v: f32, max: f32| if v < max / 2.0 { 0.5 } else { max - 0.5 };
            let on = if corner { pos2(end(at.center().x, 1000.0), end(at.center().y, 700.0)) } else { at.center() };
            assert_eq!(Window::new(false, None).pull(on, on + vec2(30.0, 30.0)), [ViewportCommand::BeginResize(way)], "{way:?}");
            let asked = Window::new(true, None).pull(on, on + vec2(30.0, 30.0));
            assert!(!asked.iter().any(|c| matches!(c, ViewportCommand::BeginResize(_))), "{way:?}: it fills the screen: {asked:?}");
        }
        // No button lies under an edge.
        let w = Window::new(false, None);
        for (act, (at, way, _)) in ACTS.into_iter().flat_map(|act| zones.map(|zone| (act, zone))) {
            assert!(!w.button(act).intersects(at), "{act:?} under {way:?}");
        }
    }

    #[test]
    fn a_mouse_thrown_into_the_corner_of_the_screen_is_on_close() {
        let corner = pos2(999.5, 0.5);
        assert_eq!(Window::new(true, None).click(corner), [ViewportCommand::Close]);
        assert!(!Window::new(false, None).click(corner).contains(&ViewportCommand::Close), "a window's corner resizes it");
    }

    #[test]
    fn a_dialog_leaves_the_frame_to_the_player() {
        let mut w = Window::new(false, Some(vec2(300.0, 200.0)));
        let (close, bar) = (w.button(Act::Close).center(), pos2(400.0, 30.0));
        assert_eq!(w.click(close), [ViewportCommand::Close]);
        assert_eq!(w.pull(bar, pos2(460.0, 50.0)), [ViewportCommand::StartDrag]);
        assert_eq!(w.pull(pos2(998.0, 400.0), pos2(1030.0, 400.0)), [ViewportCommand::BeginResize(ResizeDirection::East)]);
        assert!(!w.closed, "none of it was a click beside the dialog");
        assert_eq!(w.click(pos2(100.0, 600.0)), []);
        assert!(w.closed, "that one was");
        // One that lies on the buttons keeps its clicks.
        let mut w = Window::new(false, Some(vec2(960.0, 660.0)));
        assert_eq!(w.click(close), []);
        assert!(!w.closed);
    }

    #[test]
    fn the_keyboard_gets_to_the_buttons_only() {
        let w = Window::new(false, None);
        let reached = |id| w.ctx.read_response(id).expect("it is there").sense.contains(Sense::FOCUSABLE);
        assert!(ACTS.into_iter().all(|act| reached(Id::unique(("window-button", act)))));
        assert!(!reached(Id::unique("window-grip")) && !(0..8usize).any(|i| reached(Id::unique(("window-edge", i)))));
    }

    #[test]
    fn a_button_is_large_enough_for_the_picture_of_every_style() {
        for style in skin::STYLES {
            let look = skins::load(skin::STYLES, style.id).0.worn().expect("it loads").looks[1].expect("a regular button has a picture");
            let cut = look.normal.slice.expect("a style's pictures are cut");
            let ends = |a: u32, b: u32| cut.points(a + b);
            let corners = vec2(ends(cut.insets.left, cut.insets.right), ends(cut.insets.top, cut.insets.bottom));
            assert!(corners.x <= BUTTON.x && corners.y <= BUTTON.y, "{}: its corners take {corners}", style.id);
        }
    }
}
