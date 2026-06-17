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
    let mut img_bg = StillImage::new("", 2200.0, 1300.0, 0.0, 0.0, true, 1.0).await;
    img_bg.set_preload(tm.get_preload("assets/cauldronbg.png").unwrap());
    let btn_fail = ImageButton::new(0.0, 350.0, 2200.0, 200.0, "assets/fail.png", "assets/failhover.png").await;

    loop {
        clear_background(WHITE);
        img_bg.draw();
        if btn_fail.click() {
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
        next_frame().await;
    }
}
