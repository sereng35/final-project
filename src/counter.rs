use crate::modules::collision::check_collision;
use crate::modules::grid::draw_grid;
use crate::modules::image_button::ImageButton;
use crate::modules::preload_image::TextureManager;
use crate::modules::still_image::StillImage;

use macroquad::prelude::*;
pub async fn run(
    tm: TextureManager,
    herb: i32,
    mushroom: i32,
    magic: i32,
    petals: i32,
    water: i32,
    feather: i32,
    customer: i32,
    growth: bool,
    flavour: bool,
    transform: bool,
    energy: bool,
) -> (String, TextureManager, i32, i32, i32, i32, i32, i32, i32, bool, bool, bool, bool) {
    let btn_left = ImageButton::new(50.0, 1175.0, 75.0, 75.0, "assets/left.png", "assets/lefthover.png").await;
    let btn_help = ImageButton::new(150.0, 50.0, 75.0, 75.0, "assets/help.png", "assets/helphover.png").await;
    let btn_home = ImageButton::new(50.0, 50.0, 75.0, 75.0, "assets/home.png", "assets/homehover.png").await;
    let mut img_ff: StillImage = StillImage::new("", 1000.0, 1000.0, 200.0, 100.0, true, 1.0).await;
    img_ff.set_preload(tm.get_preload("assets/ffsprite.png").unwrap());

    let mut img_bb = StillImage::new("", 1000.0, 1000.0, 200.0, 100.0, true, 1.0).await;
    img_bb.set_preload(tm.get_preload("assets/bbsprite.png").unwrap());

    let mut img_counter = StillImage::new("", 1900.0, 300.0, 0.0, 1050.0, true, 1.0).await;
    img_counter.set_preload(tm.get_preload("assets/counter.png").unwrap());
    let mut img_bg = StillImage::new("", 2200.0, 1300.0, 0.0, 0.0, true, 1.0).await;
    img_bg.set_preload(tm.get_preload("assets/bg.png").unwrap());

    let mut customer = customer;
    let growth = growth;
    let flavour = flavour;
    let transform = transform;
    let energy = energy;

    let mut img_growth = StillImage::new("", 250.0, 225.0, 250.0, 2400.0, false, 1.0).await;
    img_growth.set_preload(tm.get_preload("assets/growth.png").unwrap());
    let mut growth_run = false;
    let mut growth_x = 2.0;
    let mut growth_y = 0.0;

    let mut img_flavour = StillImage::new("", 250.0, 225.0, 250.0, 2400.0, false, 1.0).await;
    img_flavour.set_preload(tm.get_preload("assets/flavour.png").unwrap());
    let mut flavour_run = false;
    let mut flavour_x = 2.0;
    let mut flavour_y = 0.0;

    let mut img_transform = StillImage::new("", 250.0, 225.0, 250.0, 2400.0, false, 1.0).await;
    img_transform.set_preload(tm.get_preload("assets/transform.png").unwrap());
    let mut transform_run = false;
    let mut transform_x = 2.0;
    let mut transform_y = 0.0;

    let mut img_energy = StillImage::new("", 250.0, 225.0, 250.0, 2400.0, false, 1.0).await;
    img_energy.set_preload(tm.get_preload("assets/energy.png").unwrap());
    let mut energy_run = false;
    let mut energy_x = 2.0;
    let mut energy_y = 0.0;

    loop {
        clear_background(WHITE);
        img_bg.draw();
        img_ff.draw();
        img_counter.draw();

        if btn_left.click() {
            return (
                "cauldron".to_string(),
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
            );
        }

        if btn_home.click() {
            return (
                "home".to_string(),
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
            );
        }
        if btn_help.click() {
            return (
                "help".to_string(),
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
            );
        }

        if growth == true {
            customer += 1;
            growth_run = true;
        }

        let growth_pos = img_growth.pos();
        if growth_run == true {
            if check_collision(&img_growth, &img_ff, 2) {
                if growth_pos.x == 250.0 && growth_pos.y == 2400.0 {
                    growth_x = 0.0;
                    growth_y = -2.0;
                    growth_run = false;
                }
            }
            growth_x += growth_x;
            growth_y += growth_y;
            img_growth.set_position(growth_pos);
        }
        let flavour_pos = img_flavour.pos();
        if flavour_run == true {
            if check_collision(&img_flavour, &img_ff, 2) {
                img_ff.set_preload(tm.get_preload("assets/ffsprite2.png").unwrap());
                if flavour_pos.x == 250.0 && flavour_pos.y == 2400.0 {
                    flavour_x = 0.0;
                    flavour_y = -2.0;
                    flavour_run = false;
                }
            }
            flavour_x += flavour_x;
            flavour_y += flavour_y;
            img_flavour.set_position(flavour_pos);
        }

        let transform_pos = img_transform.pos();
        if transform_run == true {
            if check_collision(&img_transform, &img_ff, 2) {
                img_ff.set_preload(tm.get_preload("assets/ffsprite2.png").unwrap());
                if transform_pos.x == 250.0 && transform_pos.y == 2400.0 {
                    transform_x = 0.0;
                    transform_y = -2.0;
                    transform_run = false;
                }
            }
            transform_x += transform_x;
            transform_y += transform_y;
            img_transform.set_position(transform_pos);
        }

        let energy_pos = img_energy.pos();
        if energy_run == true {
            if check_collision(&img_energy, &img_ff, 2) {
                img_ff.set_preload(tm.get_preload("assets/ffsprite2.png").unwrap());
                if energy_pos.x == 250.0 && energy_pos.y == 2400.0 {
                    energy_x = 0.0;
                    energy_y = -2.0;
                    energy_run = false;
                }
            }
            energy_x += energy_x;
            energy_y += energy_y;
            img_energy.set_position(energy_pos);
        }

        draw_grid(50.0, BROWN);

        next_frame().await;
    }
}
