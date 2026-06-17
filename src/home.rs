use crate::modules::grid::draw_grid;
use crate::modules::image_button::ImageButton;
use crate::modules::label::Label;
use crate::modules::preload_image::TextureManager;
use macroquad::prelude::*;

pub async fn run(tm:TextureManager, herb: i32, mushroom: i32, magic: i32, petals: i32, water: i32, feather: i32, customer: i32, growth: bool, flavour: bool, transform: bool, energy: bool) -> (String, TextureManager, i32, i32, i32, i32, i32, i32, i32, bool, bool, bool, bool) {
    let font = load_ttf_font("assets/font.ttf").await.unwrap();
    let purple = Color::from_hex(0x5f445e);
    let btn_exit = ImageButton::new(1775.0, 50.0, 75.0, 75.0, "assets/exit.png", "assets/exithover.png").await;
    let mut lbl_title = Label::new("GAME NAME", 400.0, 300.0, 250);
    lbl_title.with_font(font).with_colors(purple, Some(WHITE));
    let btn_play = ImageButton::new(400.0, 500.0, 300.0, 100.0, "assets/play.png", "assets/playhover.png").await;
    
    
    loop {
        clear_background(WHITE);
        
        if btn_exit.click() {
            return ("exit".to_string(), tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy);
        }
        
        if btn_play.click() {
            return ("counter".to_string(), tm, herb, mushroom, magic, petals, water, feather, customer, growth, flavour, transform, energy);
        }
        draw_grid(50.0, BROWN);
        
        lbl_title.draw();
        next_frame().await;
    }
}
