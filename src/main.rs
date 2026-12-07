use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "ECHO-LOOP".to_owned(),
        window_width: 960,
        window_height: 640,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(Color::from_rgba(11, 15, 26, 255));
        draw_text("ECHO-LOOP", 380.0, 320.0, 42.0, SKYBLUE);
        next_frame().await;
    }
}
