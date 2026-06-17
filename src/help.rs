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
    let mut img_bg = StillImage::new("", 2200.0, 1300.0, 0.0, 0.0, false, 1.0).await;
    img_bg.set_preload(tm.get_preload("assets/bg.png").unwrap());
    let mut img_book = StillImage::new("", 2400.0, 1000.0, -100.0, 150.0, true, 1.0).await;
    img_book.set_preload(tm.get_preload("assets/help1.png").unwrap());

    let mut btn_left = ImageButton::new(255.0, 960.0, 75.0, 75.0, "assets/left.png", "assets/lefthover.png").await;

    let mut btn_right = ImageButton::new(1825.0, 960.0, 75.0, 75.0, "assets/right.png", "assets/righthover.png").await;

    let btn_okay = ImageButton::new(900.0, 1125.0, 300.0, 200.0, "assets/ok.png", "assets/okhover.png").await;

    let mut page = 1;

    loop {
        clear_background(WHITE);
        img_bg.draw();
        img_book.draw();

        if page == 1 {
            btn_left.enabled = false;
            btn_right.enabled = true;
            img_book.set_preload(tm.get_preload(&format!("assets/help1.png")).unwrap());
        } else if page == 2 {
            btn_left.enabled = true;
            img_book.set_preload(tm.get_preload(&format!("assets/help2.png")).unwrap());
        } else if page == 3 {
            btn_right.enabled = false;
            btn_left.enabled = true;
            img_book.set_preload(tm.get_preload(&format!("assets/help3.png")).unwrap());
        }

        if btn_left.click() {
            page -= 1;
        }
        if btn_right.click() {
            page += 1;
        }

        if btn_okay.click() {
            return (
                "counter".to_string(),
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

        next_frame().await;
    }
}
