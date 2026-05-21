// src/main.rs
use std::rc::Rc;
use slint::{SharedString, VecModel};

const TZ: &[(&str, i32)] = &[
    ("EST", -5), ("PST", -8), ("MST", -7),
    ("GMT", 0), ("CET", 1), ("JST", 9),
];

slint::include_modules!();

fn calc_gmt(lh: i32, lm: i32, off: i32) -> (i32, i32) {
    let t = (lh * 60 + lm + off * 60).rem_euclid(1440);
    (t / 60, t % 60)
}

fn calc_local(gh: i32, gm: i32, off: i32) -> (i32, i32) {
    let t = (gh * 60 + gm - off * 60).rem_euclid(1440);
    (t / 60, t % 60)
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    
    // Setup timezone model
    let tz_model = Rc::new(VecModel::from(
        TZ.iter().map(|(n, _)| SharedString::from(*n)).collect::<Vec<_>>()
    ));
    ui.set_timezones(tz_model.into());
    ui.set_selected_tz(0);
    
    // Initialize times
    ui.set_local_h(12);
    ui.set_local_m(3);
    let (gh, gm) = calc_gmt(12, 3, TZ[0].1);
    ui.set_gmt_h(gh);
    ui.set_gmt_m(gm);

    // Connect explicit callbacks (hyphens → underscores)
    let h = ui.as_weak();
    ui.on_local_updated(move || {
        if let Some(ui) = h.upgrade() {
            let off = TZ[ui.get_selected_tz() as usize].1;
            let (gh, gm) = calc_gmt(ui.get_local_h(), ui.get_local_m(), off);
            ui.set_gmt_h(gh);
            ui.set_gmt_m(gm);
        }
    });

    let h = ui.as_weak();
    ui.on_gmt_updated(move || {
        if let Some(ui) = h.upgrade() {
            let off = TZ[ui.get_selected_tz() as usize].1;
            let (lh, lm) = calc_local(ui.get_gmt_h(), ui.get_gmt_m(), off);
            ui.set_local_h(lh);
            ui.set_local_m(lm);
        }
    });

    let h = ui.as_weak();
    ui.on_tz_updated(move || {
        if let Some(ui) = h.upgrade() {
            let off = TZ[ui.get_selected_tz() as usize].1;
            let (gh, gm) = calc_gmt(ui.get_local_h(), ui.get_local_m(), off);
            ui.set_gmt_h(gh);
            ui.set_gmt_m(gm);
        }
    });

    ui.run()
}
