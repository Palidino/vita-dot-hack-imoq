//! Steps `.hack//Infection`'s top page on the Vita. Each frame is a
//! `piney-draw` frame from `TopPage::step`, projected and drawn with vitaGL.
#![allow(unsafe_code)]

use std::sync::Arc;

use piney_data::archive::Archive;
use piney_data::iso::Iso;
use piney_desktop::SaveState;
use piney_desktop::soft::{self, Assets};
use piney_input::Pad;
use piney_toppage::TopPage;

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
    let mut page = TopPage::new(&mut iso, archive.clone(), SaveState::fresh()).unwrap_or_else(|e| panic!("top page: {e}"));
    let mut assets = Assets::new(archive);
    let mut pad = Pad::default();
    loop {
        if present::start_pressed() {
            present::quit();
        }
        let frame = page.step(&pad);
        let _ = page.take_requests();
        let mesh = soft::export_mesh(&frame, &mut assets);
        present::draw(&mesh);
    }
}
