//! Steps `.hack//Infection` from the title on the Vita. Each frame is a
//! `piney-draw` frame from `Demo::step` (`ccOpening_Control`), projected and
//! drawn with vitaGL.
#![allow(unsafe_code)]

use std::sync::Arc;

use piney_data::archive::Archive;
use piney_data::iso::Iso;
use piney_demo::{Config, Demo, Phase, Request};
use piney_desktop::soft::{self, Assets};
use piney_input::Pad;

mod present;

fn disc_path() -> &'static str {
    if cfg!(target_os = "vita") { "app0:game.iso" } else { "/Users/palidino/Home/vita-dothack/disc/infection.iso" }
}

fn main() {
    present::init();
    let mut iso = Iso::open(disc_path()).unwrap_or_else(|e| panic!("open disc: {e}"));
    let archive = if cfg!(target_os = "vita") {
        let (at, len) = iso.span("DATA/DATA.BIN").unwrap_or_else(|e| panic!("DATA.BIN: {e}"));
        Arc::new(
            Archive::open_image(std::path::Path::new(disc_path()), at, len).unwrap_or_else(|e| panic!("archive: {e}")),
        )
    } else {
        let bin = iso.read_path("DATA/DATA.BIN").unwrap_or_else(|e| panic!("DATA.BIN: {e}"));
        Arc::new(Archive::new(bin).unwrap_or_else(|e| panic!("archive: {e}")))
    };
    let mut config = Config::default();
    // Logo movies are not in this package. A soft reset skips them, so the
    // first picture is the title menu from ccOpening_Control.
    config.first_boot = false;
    let mut demo = Demo::new(&mut iso, &archive, config).unwrap_or_else(|e| panic!("title: {e}"));
    let mut assets = Assets::new(archive);
    let mut pad = Pad::default();
    let mut shown = false;
    loop {
        pad.read(&present::poll());
        if pad.direct.intersects(piney_input::Buttons::START) {
            present::quit();
        }
        let frame = demo.step(&pad);
        let requests = demo.take_requests();
        if requests.iter().any(|r| matches!(r, Request::Movie { .. })) {
            demo.movie_skipped();
        }
        if !shown && (!matches!(demo.phase(), Phase::Title) || frame.cmds.is_empty()) {
            continue;
        }
        shown = true;
        let drawn = soft::project(&frame, &mut assets);
        present::draw(&drawn);
    }
}
