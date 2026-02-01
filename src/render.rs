use crate::map::Map;
use crate::player::Player;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
    Frame,
};

pub struct MapWidget<'a> {
    map: &'a Map,
    player: &'a Player,
}

impl<'a> MapWidget<'a> {
    pub fn new(map: &'a Map, player: &'a Player) -> Self {
        MapWidget { map, player }
    }
}

impl<'a> Widget for MapWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::buffer::Buffer) {
        let player_x = self.player.x;
        let player_y = self.player.y;

        // Calculate viewport bounds - use full area
        let vp_width = area.width as usize;
        let vp_height = area.height as usize;

        // Center the map in the available space
        let map_display_width = self.map.width.min(vp_width);
        let map_display_height = self.map.height.min(vp_height);
        let offset_x = (vp_width.saturating_sub(map_display_width)) / 2;
        let offset_y = (vp_height.saturating_sub(map_display_height)) / 2;

        let start_x = if player_x > map_display_width / 2 {
            (player_x - map_display_width / 2).min(self.map.width.saturating_sub(map_display_width))
        } else {
            0
        };

        let start_y = if player_y > map_display_height / 2 {
            (player_y - map_display_height / 2)
                .min(self.map.height.saturating_sub(map_display_height))
        } else {
            0
        };

        for y in 0..map_display_height {
            for x in 0..map_display_width {
                let map_x = start_x + x;
                let map_y = start_y + y;

                if map_x >= self.map.width || map_y >= self.map.height {
                    continue;
                }

                let screen_x = area.x + offset_x as u16 + x as u16;
                let screen_y = area.y + offset_y as u16 + y as u16;

                // Check if this is player position
                let (symbol, color) = if map_x == player_x && map_y == player_y {
                    ('@', Color::Yellow)
                } else {
                    let tile = self.map.get(map_x, map_y).unwrap();
                    let terrain = tile.terrain();
                    // Use tile's render_color which handles fixed variation for land
                    // and real-time variation for water
                    (terrain.symbol, tile.render_color())
                };

                let idx = (screen_y as usize) * (buf.area.width as usize) + (screen_x as usize);
                if idx < buf.content.len() {
                    buf.content[idx].set_char(symbol);
                    buf.content[idx].set_fg(color);
                }
            }
        }
    }
}

pub struct StatusBarWidget<'a> {
    player: &'a Player,
    map: &'a Map,
    last_message: &'a str,
}

impl<'a> StatusBarWidget<'a> {
    pub fn new(player: &'a Player, map: &'a Map, last_message: &'a str) -> Self {
        StatusBarWidget {
            player,
            map,
            last_message,
        }
    }

    fn render_stamina_bar(&self) -> String {
        let filled = (self.player.stamina as f32 / 100.0 * 20.0) as usize;
        let empty = 20 - filled;
        format!(
            "[{}{}] {}/{}",
            "█".repeat(filled),
            "░".repeat(empty),
            self.player.stamina,
            100
        )
    }
}

impl<'a> Widget for StatusBarWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::buffer::Buffer) {
        let tile = self.map.get(self.player.x, self.player.y).unwrap();
        let terrain = tile.terrain();

        let lines = vec![
            Line::from(vec![
                Span::styled(
                    format!("🗾 Location: {} ({}) ", terrain.name_en, terrain.name_ja),
                    Style::default().fg(Color::White),
                ),
                Span::styled(
                    format!("| Elevation: {}m ", tile.elevation as i32 * 100),
                    Style::default().fg(Color::Gray),
                ),
            ]),
            Line::from(vec![
                Span::styled("Stamina: ", Style::default().fg(Color::White)),
                Span::styled(self.render_stamina_bar(), Style::default().fg(Color::Green)),
            ]),
            Line::from(vec![
                Span::styled(
                    format!("Turn: {} | Seed: {} ", self.player.turn, self.map.seed),
                    Style::default().fg(Color::Gray),
                ),
                Span::styled(
                    "[WASD] Move  [r] Rest  [q] Quit",
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(Span::styled(
                format!("> {}", self.last_message),
                Style::default().fg(Color::Yellow),
            )),
        ];

        let paragraph = Paragraph::new(lines);
        paragraph.render(area, buf);
    }
}

pub fn render_game(frame: &mut Frame, map: &Map, player: &Player, last_message: &str) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(5)])
        .split(frame.area());

    // Render map
    let map_widget = MapWidget::new(map, player);
    map_widget.render(chunks[0], frame.buffer_mut());

    // Render status bar with border
    let status_block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::Gray));
    let status_area = status_block.inner(chunks[1]);
    status_block.render(chunks[1], frame.buffer_mut());

    let status_widget = StatusBarWidget::new(player, map, last_message);
    status_widget.render(status_area, frame.buffer_mut());
}
