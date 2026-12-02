// Windows'ta release build'inde konsol penceresi acilmasin.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mascord_lib::run()
}
