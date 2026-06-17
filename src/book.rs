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
    let btn_x = ImageButton::new(1865.0, 180.0, 40.0, 40.0, "assets/exit.png", "assets/exithover.png").await;
    let mut btn_left = ImageButton::new(255.0, 960.0, 75.0, 75.0, "assets/left.png", "assets/lefthover.png").await;

    let mut btn_right = ImageButton::new(1825.0, 960.0, 75.0, 75.0, "assets/right.png", "assets/righthover.png").await;

    let mut img_pages = StillImage::new("", 1750.0, 1000.0, 200.0, 150.0, true, 1.0).await;
    img_pages.set_preload(tm.get_preload("assets/page1.png").unwrap());

    let mut img_bg = StillImage::new("", 2200.0, 1300.0, 0.0, 0.0, true, 1.0).await;
    img_bg.set_preload(tm.get_preload("assets/cauldronbg.png").unwrap());

    let mut page = 1;

    loop {
        clear_background(WHITE);
        img_bg.draw();
        img_pages.draw();

        if btn_x.click() {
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

        if page == 1 {
            btn_left.enabled = false;
        } else if page == 4 {
            btn_right.enabled = false;
        }

        if btn_right.click() && page == 1 {
            img_pages.set_preload(tm.get_preload("assets/pages2-3.png").unwrap());
            btn_left.enabled = true;
            page = 2;
        } else if btn_right.click() && page == 2 {
            img_pages.set_preload(tm.get_preload("assets/pages4-5.png").unwrap());
            page = 3;
        } else if btn_right.click() && page == 3 {
            img_pages.set_preload(tm.get_preload("assets/page6.png").unwrap());
            btn_right.enabled = false;
            page = 4;
        }

        if btn_left.click() && page == 2 {
            img_pages.set_preload(tm.get_preload("assets/page1.png").unwrap());
            page = 1;
            btn_right.enabled = true;
        } else if btn_left.click() && page == 3 {
            img_pages.set_preload(tm.get_preload("assets/pages2-3.png").unwrap());
            page = 2;
        } else if page == 4 && btn_left.click() {
            img_pages.set_preload(tm.get_preload("assets/pages4-5.png").unwrap());
            page = 3;
        }

        next_frame().await;
    }
}
