mod app;
mod input;
mod map;
mod movement;
mod player;
mod render;
mod terrain;

use app::App;

fn main() -> std::io::Result<()> {
    let mut app = App::new();
    app.run()
}
