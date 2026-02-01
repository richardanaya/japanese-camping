use crate::input::{poll_input, InputCommand};
use crate::map::Map;
use crate::movement::try_move;
use crate::player::{Player, MAX_STAMINA};
use crate::render::render_game;
use crate::terrain::TerrainType;
use crossterm::{
    terminal::{
        disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen, LeaveAlternateScreen,
    },
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, stdout};

pub struct App {
    pub map: Map,
    pub player: Player,
    pub last_message: String,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        // Generate random seed
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32;

        // Get terminal size for dynamic map generation
        let (term_width, term_height) = size().unwrap_or((80, 40));
        let map = Map::generate(seed, term_width as usize, term_height as usize);
        let (spawn_x, spawn_y) = map.find_valid_spawn();
        let player = Player::new(spawn_x, spawn_y);

        App {
            map,
            player,
            last_message: "Welcome to Japan Terrain Explorer! Use WASD to move.".to_string(),
            should_quit: false,
        }
    }

    pub fn run(&mut self) -> io::Result<()> {
        // Setup terminal
        stdout().execute(EnterAlternateScreen)?;
        enable_raw_mode()?;

        let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
        let mut last_update = std::time::Instant::now();

        loop {
            // Render
            terminal.draw(|frame| {
                render_game(frame, &self.map, &self.player, &self.last_message);
            })?;

            // Input (60 FPS = ~16ms per frame)
            match poll_input(16) {
                Ok(command) => self.handle_command(command),
                Err(_) => continue,
            }

            if self.should_quit {
                break;
            }

            // Frame rate limiting (optional, for ~60 FPS)
            let elapsed = last_update.elapsed();
            if elapsed < std::time::Duration::from_millis(16) {
                std::thread::sleep(std::time::Duration::from_millis(16) - elapsed);
            }
            last_update = std::time::Instant::now();
        }

        // Cleanup
        stdout().execute(LeaveAlternateScreen)?;
        disable_raw_mode()?;

        Ok(())
    }

    fn handle_command(&mut self, command: InputCommand) {
        match command {
            InputCommand::MoveUp => self.handle_movement(0, -1),
            InputCommand::MoveDown => self.handle_movement(0, 1),
            InputCommand::MoveLeft => self.handle_movement(-1, 0),
            InputCommand::MoveRight => self.handle_movement(1, 0),
            InputCommand::Rest => self.handle_rest(),
            InputCommand::Quit => self.should_quit = true,
            InputCommand::None => {}
        }
    }

    fn handle_movement(&mut self, dx: i32, dy: i32) {
        let result = try_move(&mut self.player, &self.map, dx, dy);
        self.last_message = result.message;

        if result.success {
            // Check if standing on special terrain
            let tile = self.map.get(self.player.x, self.player.y).unwrap();
            match tile.terrain_type {
                TerrainType::Onsen => {
                    self.last_message = "The hot spring soothes your weary body...".to_string();
                }
                TerrainType::Torii => {
                    self.last_message = "You pass beneath the sacred torii gate.".to_string();
                }
                TerrainType::Village => {
                    self.last_message = "The village welcomes you with warmth.".to_string();
                }
                _ => {}
            }
        }
    }

    fn handle_rest(&mut self) {
        let tile = self.map.get(self.player.x, self.player.y).unwrap();
        let is_onsen = matches!(tile.terrain_type, TerrainType::Onsen);
        let is_village = matches!(tile.terrain_type, TerrainType::Village);

        let regen = self.player.rest(is_onsen);

        if is_onsen {
            self.last_message = format!(
                "You soak in the onsen... Stamina +{} (Total: {}/{})",
                regen, self.player.stamina, MAX_STAMINA
            );
        } else if is_village {
            self.last_message = format!(
                "You rest in the village... Stamina +{} (Total: {}/{})",
                regen, self.player.stamina, MAX_STAMINA
            );
        } else {
            self.last_message = format!(
                "You take a moment to rest... Stamina +{} (Total: {}/{})",
                regen, self.player.stamina, MAX_STAMINA
            );
        }
    }
}
