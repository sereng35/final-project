use crate::modules::collision::check_collision;
use crate::modules::grid::draw_grid;
use crate::modules::image_button::ImageButton;
use crate::modules::listview::ListView;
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
    let purple = Color::from_hex(0x5f445e);
    let lightpurple = Color::from_hex(0x6c6282);
    let font = load_ttf_font("assets/font.ttf").await.unwrap();

    let mut img_ui = StillImage::new("", 2200.0, 1300.0, 0.0, 0.0, true, 1.0).await;
    img_ui.set_preload(tm.get_preload("assets/cauldron.png").unwrap());

    let mut img_collide = StillImage::new("", 2200.0, 1300.0, 0.0, 0.0, true, 1.0).await;
    img_collide.set_preload(tm.get_preload("assets/collide.png").unwrap());

    let mut img_herb = StillImage::new("", 250.0, 225.0, 575.0, -250.0, false, 1.0).await;
    img_herb.set_preload(tm.get_preload("assets/herb.png").unwrap());
    let mut img_mushroom = StillImage::new("", 250.0, 225.0, 575.0, -250.0, false, 1.0).await;
    img_mushroom.set_preload(tm.get_preload("assets/mushroom.png").unwrap());
    let mut img_magic = StillImage::new("", 250.0, 225.0, 575.0, -250.0, false, 1.0).await;
    img_magic.set_preload(tm.get_preload("assets/magic.png").unwrap());
    let mut img_petals = StillImage::new("", 250.0, 225.0, 575.0, -250.0, false, 1.0).await;
    img_petals.set_preload(tm.get_preload("assets/petals.png").unwrap());
    let mut img_water = StillImage::new("", 250.0, 225.0, 575.0, -250.0, false, 1.0).await;
    img_water.set_preload(tm.get_preload("assets/water.png").unwrap());
    let mut img_feather = StillImage::new("", 250.0, 225.0, 575.0, -250.0, false, 1.0).await;
    img_feather.set_preload(tm.get_preload("assets/feather.png").unwrap());

    let btn_book = ImageButton::new(1400.0, 500.0, 600.0, 350.0, "assets/book.png", "assets/bookhover.png").await;

    let mut herb = herb;
    let mut mushroom = mushroom;
    let mut magic = magic;
    let mut petals = petals;
    let mut water = water;
    let mut feather = feather;

    let mut ingredients: Vec<String> = vec![
        format!("Herb = {}", herb),
        format!("Mushroom = {}", mushroom),
        format!("Magic Mushroom = {}", magic),
        format!("Dried Petals = {}", petals),
        format!("Spring Water = {}", water),
        format!("Feather = {}", feather),
    ];

    let mut list_view = ListView::new(&ingredients, 1400.0, 190.0, 40);
    list_view.with_max_visible_items(6);
    list_view.set_width(600.0);
    list_view.with_colors(WHITE, Some(purple), Some(lightpurple));
    list_view.with_font(font.clone());

    let btn_help = ImageButton::new(175.0, 50.0, 75.0, 75.0, "assets/help.png", "assets/helphover.png").await;
    let btn_home = ImageButton::new(75.0, 50.0, 75.0, 75.0, "assets/home.png", "assets/homehover.png").await;
    let btn_serve = ImageButton::new(1850.0, 985.0, 250.0, 250.0, "assets/serve.png", "assets/servehover.png").await;

    let mut btn_herb = ImageButton::new(58.0, 945.0, 250.0, 225.0, "assets/herb.png", "assets/herbhover.png").await;
    let mut btn_mushroom = ImageButton::new(345.0, 945.0, 250.0, 225.0, "assets/mushroom.png", "assets/mushroomhover.png").await;
    let mut btn_magic = ImageButton::new(640.0, 945.0, 250.0, 225.0, "assets/magic.png", "assets/magichover.png").await;
    let mut btn_petals = ImageButton::new(925.0, 945.0, 250.0, 225.0, "assets/petals.png", "assets/petalshover.png").await;
    let mut btn_water = ImageButton::new(1210.0, 945.0, 250.0, 225.0, "assets/water.png", "assets/waterhover.png").await;
    let mut btn_feather = ImageButton::new(1500.0, 945.0, 250.0, 225.0, "assets/feather.png", "assets/featherhover.png").await;

    let mut herb_run = false;
    let mut herb_x = 2.0;
    let mut herb_y = 0.0;

    let mut mushroom_run = false;
    let mut mushroom_x = 2.0;
    let mut mushroom_y = 0.0;

    let mut magic_run = false;
    let mut magic_x = 2.0;
    let mut magic_y = 0.0;

    let mut petals_run = false;
    let mut petals_x = 2.0;
    let mut petals_y = 0.0;

    let mut water_run = false;
    let mut water_x = 2.0;
    let mut water_y = 0.0;

    let mut feather_run = false;
    let mut feather_x = 2.0;
    let mut feather_y = 0.0;

    let mut customer = customer;

    let mut growth = growth;
    let mut flavour = flavour;
    let mut transform = transform;
    let mut energy = energy;

    loop {
        clear_background(WHITE);
        img_ui.draw();
        list_view.draw();

        if btn_book.click() {
            return (
                "book".to_string(),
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

        if btn_serve.click() && customer == 1 && herb == 3 && magic == 2 && water == 2 {
            herb = 0;
            mushroom = 0;
            magic = 0;
            petals = 0;
            water = 0;
            feather = 0;
            customer = 2;
            growth = true;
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
        } else if btn_serve.click() && customer == 1 && herb != 3 && magic != 2 && water != 1 {
            herb = 0;
            mushroom = 0;
            magic = 0;
            petals = 0;
            water = 0;
            feather = 0;
            return (
                "fail".to_string(),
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

        let mut herb_pos = img_herb.pos();
        if herb_run == true {
            if herb_pos.x == 575.0 && herb_pos.y == -250.0 {
                herb_x = 0.0;
                herb_y = 2.0;
            }
            herb_pos.y += herb_y;
            herb_pos.x += herb_x;
            img_herb.set_position(herb_pos);
        }

        let mut mushroom_pos = img_mushroom.pos();
        if mushroom_run == true {
            if mushroom_pos.x == 575.0 && mushroom_pos.y == -250.0 {
                mushroom_x = 0.0;
                mushroom_y = 2.0;
            }
            mushroom_pos.y += mushroom_y;
            mushroom_pos.x += mushroom_x;
            img_mushroom.set_position(mushroom_pos);
        }

        let mut magic_pos = img_magic.pos();
        if magic_run == true {
            if magic_pos.x == 575.0 && magic_pos.y == -250.0 {
                magic_x = 0.0;
                magic_y = 2.0;
            }
            magic_pos.y += magic_y;
            magic_pos.x += magic_x;
            img_magic.set_position(magic_pos);
        }

        let mut petals_pos = img_petals.pos();
        if petals_run == true {
            if petals_pos.x == 575.0 && petals_pos.y == -250.0 {
                petals_x = 0.0;
                petals_y = 2.0;
            }
            petals_pos.y += petals_y;
            petals_pos.x += petals_x;
            img_petals.set_position(petals_pos);
        }

        let mut water_pos = img_water.pos();
        if water_run == true {
            if water_pos.x == 575.0 && water_pos.y == -250.0 {
                water_x = 0.0;
                water_y = 2.0;
            }
            water_pos.y += water_y;
            water_pos.x += water_x;
            img_water.set_position(water_pos);
        }

        let mut feather_pos = img_feather.pos();
        if feather_run == true {
            if feather_pos.x == 575.0 && feather_pos.y == -250.0 {
                feather_x = 0.0;
                feather_y = 2.0;
            }
            feather_pos.y += feather_y;
            feather_pos.x += feather_x;
            img_feather.set_position(feather_pos);
        }

        if check_collision(&img_herb, &img_collide, 2) {
            herb += 1;
            ingredients[0] = format!("Herb = {}", herb);
            list_view.clear();
            list_view.add_items(&ingredients);
            herb_run = false;
            herb_pos.x = 575.0;
            herb_pos.y = -250.0;
            img_herb.set_position(herb_pos);
            btn_herb.enabled = true;
            btn_mushroom.enabled = true;
            btn_magic.enabled = true;
            btn_petals.enabled = true;
            btn_water.enabled = true;
            btn_feather.enabled = true;
        }

        if check_collision(&img_mushroom, &img_collide, 2) {
            mushroom += 1;
            ingredients[1] = format!("Mushroom = {}", mushroom);
            list_view.clear();
            list_view.add_items(&ingredients);
            mushroom_run = false;
            mushroom_pos.x = 575.0;
            mushroom_pos.y = -250.0;
            img_mushroom.set_position(mushroom_pos);
            btn_herb.enabled = true;
            btn_mushroom.enabled = true;
            btn_magic.enabled = true;
            btn_petals.enabled = true;
            btn_water.enabled = true;
            btn_feather.enabled = true;
        }

        if check_collision(&img_magic, &img_collide, 2) {
            magic += 1;
            ingredients[2] = format!("Magic Mushroom = {}", magic);
            list_view.clear();
            list_view.add_items(&ingredients);
            magic_run = false;
            magic_pos.x = 575.0;
            magic_pos.y = -250.0;
            img_magic.set_position(magic_pos);
            btn_herb.enabled = true;
            btn_mushroom.enabled = true;
            btn_magic.enabled = true;
            btn_petals.enabled = true;
            btn_water.enabled = true;
            btn_feather.enabled = true;
        }

        if check_collision(&img_petals, &img_collide, 2) {
            petals += 1;
            ingredients[3] = format!("Petals = {}", petals);
            list_view.clear();
            list_view.add_items(&ingredients);
            petals_run = false;
            petals_pos.x = 575.0;
            petals_pos.y = -250.0;
            img_petals.set_position(petals_pos);
            btn_herb.enabled = true;
            btn_mushroom.enabled = true;
            btn_magic.enabled = true;
            btn_petals.enabled = true;
            btn_water.enabled = true;
            btn_feather.enabled = true;
        }

        if check_collision(&img_water, &img_collide, 2) {
            water += 1;
            ingredients[4] = format!("Water = {}", water);
            list_view.clear();
            list_view.add_items(&ingredients);
            water_run = false;
            water_pos.x = 575.0;
            water_pos.y = -250.0;
            img_water.set_position(water_pos);
            btn_herb.enabled = true;
            btn_mushroom.enabled = true;
            btn_magic.enabled = true;
            btn_petals.enabled = true;
            btn_water.enabled = true;
            btn_feather.enabled = true;
        }

        if check_collision(&img_feather, &img_collide, 2) {
            feather += 1;
            ingredients[5] = format!("Feather = {}", feather);
            list_view.clear();
            list_view.add_items(&ingredients);
            feather_run = false;
            feather_pos.x = 575.0;
            feather_pos.y = -250.0;
            img_feather.set_position(feather_pos);
            btn_herb.enabled = true;
            btn_mushroom.enabled = true;
            btn_magic.enabled = true;
            btn_petals.enabled = true;
            btn_water.enabled = true;
            btn_feather.enabled = true;
        }

        if btn_herb.click() {
            herb_run = true;
            btn_herb.enabled = false;
            btn_mushroom.enabled = false;
            btn_magic.enabled = false;
            btn_petals.enabled = false;
            btn_water.enabled = false;
            btn_feather.enabled = false;
        } else if btn_mushroom.click() {
            mushroom_run = true;
            btn_herb.enabled = false;
            btn_mushroom.enabled = false;
            btn_magic.enabled = false;
            btn_petals.enabled = false;
            btn_water.enabled = false;
            btn_feather.enabled = false;
        } else if btn_magic.click() {
            magic_run = true;
            btn_herb.enabled = false;
            btn_mushroom.enabled = false;
            btn_magic.enabled = false;
            btn_petals.enabled = false;
            btn_water.enabled = false;
            btn_feather.enabled = false;
        } else if btn_petals.click() {
            petals_run = true;
            btn_herb.enabled = false;
            btn_mushroom.enabled = false;
            btn_magic.enabled = false;
            btn_petals.enabled = false;
            btn_water.enabled = false;
            btn_feather.enabled = false;
        } else if btn_water.click() {
            water_run = true;
            btn_herb.enabled = false;
            btn_mushroom.enabled = false;
            btn_magic.enabled = false;
            btn_petals.enabled = false;
            btn_water.enabled = false;
            btn_feather.enabled = false;
        } else if btn_feather.click() {
            feather_run = true;
            btn_herb.enabled = false;
            btn_mushroom.enabled = false;
            btn_magic.enabled = false;
            btn_petals.enabled = false;
            btn_water.enabled = false;
            btn_feather.enabled = false;
        }

        draw_grid(50.0, BROWN);
        img_herb.draw();
        img_mushroom.draw();
        img_magic.draw();
        img_petals.draw();
        img_water.draw();
        img_feather.draw();
        next_frame().await;
    }
}
