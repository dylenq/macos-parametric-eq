pub mod controls;
pub mod curve;
pub mod graphic;
pub mod presets;
#[cfg(test)]
mod screenshots;
pub mod theme;

use crate::state::{Band, Settings};
use controls::{Level, Status};
use eframe::egui::{Align2, CentralPanel, Frame, Id, Margin, Panel, Rect, RichText, Ui, Window, vec2};
use presets::PresetAction;

/// Room the lower panel starts with: the mode, bands or sliders, buttons and tone controls.
const EDITOR_HEIGHT: f32 = 300.0;
/// Over full scale by less than this still counts as fitting.
const OVER_THRESHOLD_DB: f32 = 0.05;
const FULL_MESSAGE: &str = "All 16 bands are in use. Remove one to add another.";
/// Shown with the hint when no audio arrives, to open the pane where EQ is allowed.
const PRIVACY_BUTTON: &str = "Open Privacy Settings";

/// The indices of the bands, ascending by frequency. Equal frequencies keep storage order.
pub(crate) fn bands_by_frequency(bands: &[Band]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..bands.len()).collect();
    order.sort_by(|&a, &b| {
        bands[a]
            .freq
            .partial_cmp(&bands[b].freq)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    order
}

/// The order the bands are shown in, ascending by frequency. While the pointer is down the
/// order from the start of the gesture is kept, so rows and nodes do not swap places under
/// the user's hand; it is recomputed once the pointer is released.
pub(crate) fn display_order(ui: &Ui, bands: &[Band]) -> Vec<usize> {
    let id = Id::new("band-display-order");
    if ui.input(|i| i.pointer.any_down())
        && let Some(cached) = ui.data(|d| d.get_temp::<Vec<usize>>(id))
        && is_permutation(&cached, bands.len())
    {
        return cached;
    }
    let order = bands_by_frequency(bands);
    ui.data_mut(|d| d.insert_temp(id, order.clone()));
    order
}

/// Whether `order` is a permutation of `0..len`.
fn is_permutation(order: &[usize], len: usize) -> bool {
    order.len() == len
        && order.iter().all(|&i| i < len)
        && order.iter().sum::<usize>() == (0..len).sum::<usize>()
}

/// What the window asks of the app during a frame, besides direct edits to the settings.
#[derive(Default)]
pub struct Requests {
    pub preset: Option<PresetAction>,
    /// A message for the status line.
    pub notice: Option<String>,
    /// A message for an edit made this frame, offered with Undo.
    pub undoable: Option<String>,
    /// The Undo next to a message was clicked.
    pub undo: bool,
    /// Whether the sweep settings panel should be open.
    pub sweep_panel: Option<bool>,
    /// Something done with the A/B comparison.
    pub ab: Option<AbRequest>,
    /// Open the System Settings pane where EQ is allowed to capture system audio.
    pub open_privacy: bool,
}

/// What can be asked of the A/B comparison from the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbRequest {
    /// Remember the current sound as A.
    Set,
    /// Switch between A and the current settings.
    Toggle,
    /// Forget A.
    Clear,
}

/// The A/B comparison as the window shows it.
pub struct AbView {
    pub hearing_a: bool,
    /// How far A and the current settings are turned down to match, in dB.
    pub trims: (f32, f32),
    /// The sound remembered as A.
    pub reference: crate::state::EqState,
}

/// What the window shows besides the settings it edits.
pub struct View {
    pub level: Level,
    pub status: Status,
    /// Nothing has come through the tap for a while, so the window says how to allow it.
    pub silent: bool,
    /// The rate the curve is drawn for.
    pub sample_rate: f64,
    /// The curve takes the arrow keys, unless a sheet needs them.
    pub keys: bool,
    /// Where the diagnostic sweep is right now: the frequency it is on, and how far through
    /// it is, or None when no sweep is playing.
    pub sweep: Option<(f32, f32)>,
    /// Whether the sweep settings panel is open.
    pub sweep_open: bool,
    /// A sweep can start: the engine is running. Until something has played it is not.
    pub sweep_ready: bool,
    /// The A/B comparison, once A has been set.
    pub ab: Option<AbView>,
}

/// Lays out the window: the top bar, the curve, and the bands or sliders under it. Returns
/// what was asked of the app, and the rect the curve was given.
pub fn window(ui: &mut Ui, settings: &mut Settings, selected: &mut Option<usize>, view: &View) -> (Requests, Rect) {
    let mut requests = Requests::default();
    let p = &theme::palette(ui);
    let panel = |margin: Margin| Frame::new().fill(p.window).inner_margin(margin);
    // The top margin clears the transparent title bar and its window buttons.
    Panel::top("top")
        .frame(panel(Margin { left: 16, right: 16, top: 38, bottom: 10 }))
        .show_separator_line(false)
        .show(ui, |ui| {
            controls::top_bar(ui, settings, view, &mut requests);
            if view.silent {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(
                            "No audio detected. If something is playing, allow EQ in System \
                             Settings > Privacy & Security > Screen & System Audio Recording.",
                        )
                        .small()
                        .color(p.secondary),
                    );
                    if ui.small_button(PRIVACY_BUTTON).clicked() {
                        requests.open_privacy = true;
                    }
                });
            }
        });
    Panel::bottom("bands")
        .frame(panel(Margin { left: 8, right: 16, top: 8, bottom: 12 }))
        .show_separator_line(false)
        .resizable(true)
        .default_size(EDITOR_HEIGHT)
        .min_size(200.0)
        .show(ui, |ui| {
            controls::editor(ui, &mut settings.eq, selected, view.ab.as_ref(), &mut requests);
        });
    let curve = CentralPanel::default()
        .frame(panel(Margin { left: 16, right: 16, top: 4, bottom: 4 }))
        .show(ui, |ui| {
            let (eq, marks) = settings.eq_and_marks();
            let overlays = curve::Overlays {
                sweep: view.sweep,
                marks,
                reference: view.ab.as_ref().map(|ab| (&ab.reference, ab.hearing_a)),
            };
            curve::show(ui, eq, selected, view.sample_rate, view.keys, overlays, &mut requests);
        })
        .response
        .rect;
    // A floating panel for the sweep's settings, low on the right where the band list
    // leaves room, so it never hides the curve the sweep is drawn on.
    if view.sweep_open {
        let mut open = true;
        Window::new("Sweep settings")
            .id(eframe::egui::Id::new("sweep-settings"))
            .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0))
            .resizable(false)
            .collapsible(false)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                let (eq, marks) = settings.eq_and_marks();
                controls::sweep_panel(ui, eq, marks, view.sweep);
            });
        requests.sweep_panel = Some(open);
    }
    (requests, curve)
}

/// "80 Hz", "1.2 kHz".
pub fn format_freq(freq: f32) -> String {
    if freq < 1_000.0 {
        let decimals = if freq < 100.0 && freq.fract() != 0.0 { 1 } else { 0 };
        format!("{freq:.decimals$} Hz")
    } else {
        format!("{} kHz", trim_decimals(freq / 1_000.0, 2))
    }
}

/// A slider frequency as printed under it: "31.5", "250", "1k", "12.5k".
pub fn short_freq(freq: f32) -> String {
    if freq < 1_000.0 {
        trim_decimals(freq, 1)
    } else {
        format!("{}k", trim_decimals(freq / 1_000.0, 1))
    }
}

fn trim_decimals(value: f32, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}

/// "+3.5 dB", "−2.0 dB" with a true minus sign, and "0 dB".
pub fn format_gain(db: f32) -> String {
    let tenths = (db * 10.0).round() as i32;
    match tenths {
        0 => "0 dB".into(),
        _ => {
            let sign = if tenths > 0 { '+' } else { '\u{2212}' };
            format!("{sign}{}.{} dB", tenths.abs() / 10, tenths.abs() % 10)
        }
    }
}

/// "L 30", "Centre", "R 30".
pub fn format_balance(balance: f32) -> String {
    let percent = (balance * 100.0).round() as i32;
    match percent {
        0 => "Centre".into(),
        p if p < 0 => format!("L {}", -p),
        p => format!("R {p}"),
    }
}

/// Rounds a frequency to three significant digits while dragging: 1234 Hz becomes 1230.
pub fn snap_freq(freq: f32) -> f32 {
    if freq <= 0.0 || !freq.is_finite() {
        return freq;
    }
    let step = 10f32.powi(freq.log10().floor() as i32 - 2);
    (freq / step).round() * step
}

/// Rounds a gain to a tenth of a dB, and to exactly 0 near it.
pub fn snap_gain(db: f32) -> f32 {
    if db.abs() <= 0.25 { 0.0 } else { (db * 10.0).round() / 10.0 }
}

/// A number as people type it: spaces ignored, a true minus or a hyphen, and a comma read
/// as a decimal point ("1,5"). With `thousands`, a comma before three digits separates
/// thousands instead ("1,500"), which only frequencies are large enough to need: a Q of
/// "0,707" is not 707.
fn number(text: &str, thousands: bool) -> Option<f64> {
    let text: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '\u{2212}' { '-' } else { c })
        .collect();
    let thousands = thousands
        && !text.contains('.')
        && text.contains(',')
        && text.split(',').skip(1).all(|group| group.len() == 3);
    let text = if thousands { text.replace(',', "") } else { text.replace(',', ".") };
    let valid = !text.is_empty()
        && text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'));
    text.parse().ok().filter(|v: &f64| valid && v.is_finite())
}

/// A frequency: "1500", "1.5k", "1.5 kHz", "800 Hz".
pub fn parse_freq(text: &str) -> Option<f64> {
    let text = text.trim().to_lowercase();
    if let Some(khz) = text.strip_suffix("khz").or_else(|| text.strip_suffix('k')) {
        return number(khz, false).map(|v| v * 1_000.0);
    }
    number(text.strip_suffix("hz").unwrap_or(&text), true)
}

/// A gain: "-3", "+2.5 dB". Also reads Q, and the other small numbers.
pub fn parse_gain(text: &str) -> Option<f64> {
    let text = text.trim().to_lowercase();
    number(text.strip_suffix("db").unwrap_or(&text), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(format_freq(80.0), "80 Hz");
        assert_eq!(format_freq(31.5), "31.5 Hz");
        assert_eq!(format_freq(1_250.0), "1.25 kHz");
        assert_eq!(format_freq(16_000.0), "16 kHz");
        assert_eq!(short_freq(31.5), "31.5");
        assert_eq!(short_freq(1_000.0), "1k");
        assert_eq!(short_freq(12_500.0), "12.5k");
        assert_eq!(format_gain(3.5), "+3.5 dB");
        assert_eq!(format_gain(-12.0), "\u{2212}12.0 dB");
        assert_eq!(format_gain(0.04), "0 dB");
        assert_eq!(format_balance(-0.3), "L 30");
        assert_eq!(format_balance(0.004), "Centre");
        assert_eq!(format_balance(1.0), "R 100");
    }

    #[test]
    fn snapping() {
        assert_eq!(snap_freq(1_234.5), 1_230.0);
        assert!((snap_freq(31.47) - 31.5).abs() < 1e-4);
        assert_eq!(snap_freq(19_987.0), 20_000.0);
        assert_eq!(snap_gain(0.2), 0.0);
        assert_eq!(snap_gain(-0.26), -0.3);
        assert_eq!(snap_gain(3.46), 3.5);
    }

    #[test]
    fn parsing() {
        assert_eq!(parse_freq("1.5k"), Some(1_500.0));
        assert_eq!(parse_freq(" 1,5 kHz "), Some(1_500.0));
        assert_eq!(parse_freq("800 Hz"), Some(800.0));
        assert_eq!(parse_freq("1500"), Some(1_500.0));
        assert_eq!(parse_freq("1,500 Hz"), Some(1_500.0));
        assert_eq!(parse_freq("12,500"), Some(12_500.0));
        assert_eq!(parse_freq("1,5k"), Some(1_500.0));
        assert_eq!(parse_freq("abc"), None);
        assert_eq!(parse_freq("1e3"), None);
        assert_eq!(parse_freq("NaN"), None);
        assert_eq!(parse_gain("\u{2212}3 dB"), Some(-3.0));
        assert_eq!(parse_gain("+2.5"), Some(2.5));
        assert_eq!(parse_gain(""), None);
        // A decimal comma before three digits is still a decimal comma outside frequencies.
        assert_eq!(parse_gain("0,707"), Some(0.707));
        assert_eq!(parse_gain("-2,125 dB"), Some(-2.125));
        assert_eq!(parse_freq("1,500k"), Some(1_500.0));
    }
}

#[cfg(test)]
mod mark_tests {
    use super::controls::{Level, Status};
    use super::{View, theme};
    use crate::dsp::sweep::mark_frequency;
    use crate::state::{FilterKind, Settings};
    use eframe::egui::{self, Event, Key, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};

    const SIZE: egui::Vec2 = vec2(1120.0, 640.0);

    /// Runs one frame of the window with a sweep `progress` of the way through, feeding it
    /// `events`. Returns the rect the curve's panel was given.
    fn frame(ctx: &egui::Context, settings: &mut Settings, progress: f32, events: Vec<Event>) -> Rect {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SIZE)),
            events,
            ..RawInput::default()
        };
        let mut curve = Rect::NOTHING;
        let mut selected = None;
        let mut output = ctx.run_ui(input, |ui| {
            let view = View {
                level: Level { output_db: -20.0, clipped: false },
                status: Status { text: "Speakers".into(), undo: false },
                silent: false,
                sample_rate: 48_000.0,
                keys: true,
                sweep: Some((1_000.0, progress)),
                sweep_open: false,
                sweep_ready: true,
                ab: None,
            };
            curve = super::window(ui, settings, &mut selected, &view).1;
        });
        output.textures_delta.clear();
        curve
    }

    #[test]
    fn space_marks_the_peak_and_a_click_on_its_pin_adds_a_cut() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut settings = Settings::default();
        settings.eq.sweep.enabled = true;
        settings.eq.sweep.duration = 10.0;
        for _ in 0..3 {
            frame(&ctx, &mut settings, 0.5, Vec::new());
        }
        let space = Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
        let curve = frame(&ctx, &mut settings, 0.5, vec![space]);
        let expected = mark_frequency(&settings.eq.sweep, 0.5);
        assert_eq!(settings.marks(), [expected]);

        // The pin sits on the plot's bottom edge, at the mark's place on the log axis. The
        // plot is the curve panel less its margins (16 at the sides, 4 above and below),
        // the 30-point dB scale on the left and the 20-point frequency labels below.
        let plot = Rect::from_min_max(curve.min + vec2(16.0 + 30.0, 4.0), curve.max - vec2(16.0, 4.0 + 20.0));
        let t = (expected / 20.0).ln() / 1_000f32.ln();
        let pin = pos2(plot.left() + t * plot.width(), plot.bottom() - 12.0);
        let bands = settings.eq.bands.len();
        let press = |pressed| Event::PointerButton { pos: pin, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        frame(&ctx, &mut settings, 0.5, vec![Event::PointerMoved(pin)]);
        frame(&ctx, &mut settings, 0.5, vec![press(true)]);
        frame(&ctx, &mut settings, 0.5, vec![press(false)]);
        assert_eq!(settings.eq.bands.len(), bands + 1);
        let cut = settings.eq.bands.last().unwrap();
        assert_eq!((cut.kind, cut.gain_db, cut.q), (FilterKind::Peak, -3.0, 4.0));
        assert!((cut.freq / expected).log2().abs() < 0.01, "{} vs {expected}", cut.freq);
    }
}

#[cfg(test)]
mod ab_tests {
    use super::controls::{Level, Status};
    use super::{AbRequest, AbView, View};
    use crate::state::Settings;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// Lays out the window with `ab`, clicks the button labelled `label`, and returns what
    /// the window asked of the A/B.
    fn click(ab: Option<AbView>, label: &str) -> Option<AbRequest> {
        let state = (Settings::default(), None::<AbRequest>);
        let mut harness = Harness::builder()
            .with_size(eframe::egui::vec2(1120.0, 640.0))
            .build_ui_state(
                move |ui, (settings, asked): &mut (Settings, Option<AbRequest>)| {
                    let view = View {
                        level: Level { output_db: -20.0, clipped: false },
                        status: Status { text: "Speakers".into(), undo: false },
                        silent: false,
                        sample_rate: 48_000.0,
                        keys: true,
                        sweep: None,
                        sweep_open: false,
                        sweep_ready: true,
                        ab: ab.as_ref().map(|ab| AbView { reference: ab.reference.clone(), ..*ab }),
                    };
                    let (requests, _) = super::window(ui, settings, &mut None, &view);
                    if requests.ab.is_some() {
                        *asked = requests.ab;
                    }
                },
                state,
            );
        harness.run();
        harness.get_by_label(label).click();
        harness.run();
        harness.state().1
    }

    #[test]
    fn set_a_then_switch_between_the_sides() {
        assert_eq!(click(None, "Set A"), Some(AbRequest::Set));
        let set = |hearing_a| AbView { hearing_a, trims: (-0.8, 0.0), reference: Default::default() };
        assert_eq!(click(Some(set(false)), "A"), Some(AbRequest::Toggle));
        assert_eq!(click(Some(set(true)), "B"), Some(AbRequest::Toggle));
        // Clicking the side already playing does nothing.
        assert_eq!(click(Some(set(true)), "A"), None);
        assert_eq!(click(Some(set(true)), "\u{00d7}"), Some(AbRequest::Clear));
    }
}

#[cfg(test)]
mod silence_tests {
    use super::controls::{Level, Status};
    use super::{PRIVACY_BUTTON, View};
    use crate::state::Settings;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// Lays out the window, `silent` or not, and returns whether the button to open the
    /// privacy settings is there, and whether a click on it asked for them.
    fn privacy_button(silent: bool) -> (bool, bool) {
        let mut harness = Harness::builder()
            .with_size(eframe::egui::vec2(1120.0, 640.0))
            .build_ui_state(
                move |ui, (settings, asked): &mut (Settings, bool)| {
                    let view = View {
                        level: Level { output_db: -60.0, clipped: false },
                        status: Status { text: "Waiting for audio…".into(), undo: false },
                        silent,
                        sample_rate: 48_000.0,
                        keys: true,
                        sweep: None,
                        sweep_open: false,
                        sweep_ready: false,
                        ab: None,
                    };
                    *asked |= super::window(ui, settings, &mut None, &view).0.open_privacy;
                },
                (Settings::default(), false),
            );
        harness.run();
        let Some(button) = harness.query_by_label(PRIVACY_BUTTON) else {
            return (false, false);
        };
        button.click();
        harness.run();
        (true, harness.state().1)
    }

    #[test]
    fn silence_offers_the_privacy_settings() {
        assert_eq!(privacy_button(true), (true, true));
        assert_eq!(privacy_button(false), (false, false));
    }
}

#[cfg(test)]
mod order_tests {
    use super::bands_by_frequency;
    use crate::state::{Band, FilterKind};

    fn band(freq: f32) -> Band {
        Band::new(FilterKind::Peak, freq)
    }

    #[test]
    fn ascending_with_ties_in_storage_order() {
        let bands = [band(1_000.0), band(100.0), band(500.0), band(100.0), band(8_000.0)];
        assert_eq!(bands_by_frequency(&bands), vec![1, 3, 2, 0, 4]);
    }

    #[test]
    fn empty_and_single() {
        assert!(bands_by_frequency(&[]).is_empty());
        assert_eq!(bands_by_frequency(&[band(100.0)]), vec![0]);
    }
}

#[cfg(test)]
mod frame_tests {
    use super::controls::{Level, Status};
    use super::{View, presets};
    use crate::state::{Mode, Settings};
    use eframe::egui::{self, RawInput, Rect, pos2, vec2};

    /// Lays out the whole window for a few frames at a given size, as the app does, and
    /// returns the height the curve was left with.
    fn frames(settings: &mut Settings, selected: &mut Option<usize>, size: egui::Vec2) -> f32 {
        let ctx = egui::Context::default();
        // The app's own fonts and spacing, which decide how tall each row is.
        super::theme::install(&ctx);
        let mut curve_height = 0.0;
        for frame in 0..60 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
                time: Some(frame as f64 / 60.0),
                ..RawInput::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let view = View {
                    level: Level { output_db: -12.0, clipped: frame == 1 },
                    status: Status { text: "Speakers · 48.0 kHz".into(), undo: frame == 2 },
                    silent: frame == 3,
                    sample_rate: 48_000.0,
                    keys: true,
                    sweep: None,
                    sweep_open: false,
                    sweep_ready: true,
                    ab: None,
                };
                curve_height = super::window(ui, settings, selected, &view).1.height();
            });
            // Nothing draws here, so the font atlas updates are dropped on purpose.
            output.textures_delta.clear();
        }
        curve_height
    }

    #[test]
    fn every_view_lays_out_without_panicking() {
        for size in [vec2(920.0, 640.0), vec2(640.0, 440.0), vec2(1800.0, 1100.0)] {
            let mut settings = Settings::default();
            settings.save_preset("Mine").unwrap();
            let mut selected = Some(2);
            settings.eq.bass_db = 6.0;
            settings.eq.clip_protection = false;
            let curve = frames(&mut settings, &mut selected, size);
            println!("{size:?}: curve {curve}");
            // The bands must leave the curve most of the window.
            assert!(curve >= size.y * 0.3, "{size:?}: curve squeezed to {curve}");

            settings.eq.bands.clear();
            frames(&mut settings, &mut selected, size);

            settings.eq.mode = Mode::Graphic;
            for count in [5, 10, 15, 31] {
                settings.eq.graphic.set_band_count(count);
                settings.eq.graphic.gains_db.fill(12.0);
                let curve = frames(&mut settings, &mut None, size);
                println!("{size:?} graphic {count}: curve {curve}");
                assert!(curve >= size.y * 0.3, "{size:?}: curve squeezed to {curve}");
            }
            settings.eq.bypass = true;
            frames(&mut settings, &mut None, size);
            assert_eq!(presets::active_user_preset(&settings), Some(4));
        }
    }
}
