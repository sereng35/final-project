/*
By: <Seren Greig>
Date: 2026-06-05
Program Details: <An apothecary simulator where you receive a request and must make it, you have lives and cannot mess up.>
*/
mod modules;
use crate::modules::preload_image::LoadingScreenOptions;
use crate::modules::preload_image::TextureManager;
use crate::modules::scale::use_virtual_resolution;

mod book;
mod cauldron;
mod counter;
mod fail;
mod help;
mod home;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Program Name".to_owned(),
        window_width: 2200,
        window_height: 1300,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut tm = TextureManager::new();

    let loading_options = LoadingScreenOptions {
        title: Some("MY GAME".to_string()),
        background_color: WHITE,
        bar_fill_color: GOLD,
        // Use default values for other options
        ..Default::default()
    };
    tm.preload_with_loading_screen(
        [
            "assets/exit.png",
            "assets/exithover.png",
            "assets/play.png",
            "assets/playhover.png",
            "assets/left.png",
            "assets/lefthover.png",
            "assets/right.png",
            "assets/righthover.png",
            "assets/ffsprite.png",
            "assets/ffsprite2.png",
            "assets/home.png",
            "assets/homehover.png",
            "assets/help.png",
            "assets/helphover.png",
            "assets/ok.png",
            "assets/okhover.png",
            "assets/counter.png",
            "assets/bg.png",
            "assets/herb.png",
            "assets/herbhover.png",
            "assets/feather.png",
            "assets/featherhover.png",
            "assets/mushroom.png",
            "assets/mushroomhover.png",
            "assets/magic.png",
            "assets/magichover.png",
            "assets/water.png",
            "assets/waterhover.png",
            "assets/petals.png",
            "assets/petalshover.png",
            "assets/cauldron.png",
            "assets/bbsprite.png",
            "assets/bbsprite2.png",
            "assets/rrsprite.png",
            "assets/rrsprite2.png",
            "assets/collide.png",
            "assets/book.png",
            "assets/bookhover.png",
            "assets/cauldronbg.png",
            "assets/page1.png",
            "assets/pages2-3.png",
            "assets/pages4-5.png",
            "assets/page6.png",
            "assets/serve.png",
            "assets/servehover.png",
            "assets/help1.png",
            "assets/help2.png",
            "assets/fail.png",
            "assets/failhover.png",
            "assets/help3.png",
        ],
        Some(loading_options),
    )
    .await;

    let mut current_screen = "counter".to_string();
    let mut last_switch = get_time() - 0.02;

    let mut herb = 0;
    let mut mushroom = 0;
    let mut magic = 0;
    let mut petals = 0;
    let mut water = 0;
    let mut feather = 0;

    let mut customer = 1;

    let mut growth = false;
    let mut flavour = false;
    let mut transform = false;
    let mut energy = false;

    loop {
        use_virtual_resolution(2200.0, 1300.0);
        if get_time() - last_switch > 0.01 {
            (
                current_screen,
                tm,
                herb,
                mushroom,
                magic,
                petals,
                water,
                feather,
                customer,
                growth,
                flavour,
                transform,
                energy,
            ) = match current_screen.as_str() {
                "home" => {
                    home::run(
                        tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy,
                    )
                    .await
                }
                "counter" => {
                    counter::run(
                        tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy,
                    )
                    .await
                }
                "cauldron" => {
                    cauldron::run(
                        tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy,
                    )
                    .await
                }
                "help" => {
                    help::run(
                        tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy,
                    )
                    .await
                }
                "book" => {
                    book::run(
                        tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy,
                    )
                    .await
                }
                "fail" => {
                    fail::run(
                        tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy,
                    )
                    .await
                }
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}
