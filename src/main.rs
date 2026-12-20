use std::f32::consts::FRAC_PI_2;

use rune::tok::{self, type_};
use rune::{App, AppSpec, Cx, El, ScrollSpec, WindowOptions, col, el, icon, row, text};

#[derive(Default)]
struct State;

fn sample(label: &str, body: El) -> El {
    let t = tok::theme(true);
    col().gap(6.0).items_center()
        .child(el().size(56.0, 56.0).radius(8.0).fill(t.control_off).center().child(body))
        .child(text(label).font(type_::LABEL).color(t.text))
}

fn chevron(turn: f32) -> El {
    icon(&rune_kit::glyphs::CHEVRON_RIGHT, 24.0).color(tok::theme(true).text).rotate(turn)
}

fn square(turn: f32) -> El {
    el().size(28.0, 28.0).fill(tok::accent(0, true)).center().child(el().size(12.0, 12.0).fill(tok::theme(true).bg)).rotate(turn)
}

fn view(_: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let samples = row().gap(16.0)
        .child(sample("icon", chevron(0.0)))
        .child(sample("icon 90°", chevron(FRAC_PI_2)))
        .child(sample("box", square(0.0)))
        .child(sample("box 30°", square(0.5)));
    let mut rows = col().gap(4.0);
    for i in 1..=12 {
        rows = rows.child(el().key(format!("row-{i}")).w_full().h(28.0).radius(6.0).fill(t.control_off).center()
            .child(text(format!("Row {i}")).color(t.text)));
    }
    let list = col().key("list").w_full().h(200.0).min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).scroll_margin(16.0)
        .child(rows);
    let root = col().w_full().h_full().px(16.0).py(16.0).gap(16.0);
    let root = if on("REPRO_NO_BG") { root } else { root.fill(t.bg) };
    root.child(samples)
        .child(text("Scroll view, bottom edge fade:").color(t.text))
        .child(list)
}

fn on(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

fn main() {
    let spec = AppSpec::<State> {
        scenes: &[("default", |_| {})],
        ..AppSpec::new("WARP layers", (360.0, 340.0), State::default, view)
    };
    let window = WindowOptions::default()
        .transparent(on("REPRO_TRANSPARENT"))
        .borderless(on("REPRO_BORDERLESS"))
        .always_on_top(on("REPRO_ON_TOP"));
    App::new(spec).window_options(window).run();
}
