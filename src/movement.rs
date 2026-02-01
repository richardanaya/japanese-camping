use crate::map::Map;
use crate::player::Player;
use crate::terrain::Terrain;

pub struct MovementResult {
    pub success: bool,
    #[allow(dead_code)]
    pub cost: i32,
    pub message: String,
}

pub fn calculate_movement_cost(from_elev: u8, to_elev: u8, terrain: &Terrain) -> f32 {
    let base_cost = terrain.base_movement_cost;

    if base_cost == 0.0 || !terrain.passable {
        return 0.0; // Impassable
    }

    let elev_diff = to_elev as i32 - from_elev as i32;

    let elev_multiplier = match elev_diff {
        0 => 1.0,
        -1 => 0.5,
        -2 => 0.3,
        ..=-3 => 0.2,
        1 => 3.0,
        2 => 5.0,
        3.. => 8.0,
    };

    base_cost * elev_multiplier
}

pub fn try_move(player: &mut Player, map: &Map, dx: i32, dy: i32) -> MovementResult {
    let new_x = player.x as i32 + dx;
    let new_y = player.y as i32 + dy;

    if !map.is_valid_position(new_x, new_y) {
        return MovementResult {
            success: false,
            cost: 0,
            message: "You cannot go that way...".to_string(),
        };
    }

    let new_x = new_x as usize;
    let new_y = new_y as usize;

    let current_tile = map.get(player.x, player.y).unwrap();
    let target_tile = map.get(new_x, new_y).unwrap();

    let terrain = target_tile.terrain();

    // Check passability
    if !terrain.passable {
        let message = match target_tile.terrain_type {
            crate::terrain::TerrainType::Ocean => {
                "The sea stretches endlessly before you...".to_string()
            }
            crate::terrain::TerrainType::River => {
                "The river flows too swiftly to cross here...".to_string()
            }
            _ => "You cannot pass...".to_string(),
        };
        return MovementResult {
            success: false,
            cost: 0,
            message,
        };
    }

    let cost_f = calculate_movement_cost(current_tile.elevation, target_tile.elevation, &terrain);
    let cost = cost_f.ceil() as i32;

    if !player.can_move(cost) {
        return MovementResult {
            success: false,
            cost: 0,
            message: "You are too exhausted to continue...".to_string(),
        };
    }

    player.move_to(new_x, new_y);
    player.consume_stamina(cost);

    let move_message = format!(
        "Moved to {} ({}) - Elevation: {}m",
        terrain.name_en,
        terrain.name_ja,
        target_tile.elevation as i32 * 100
    );

    MovementResult {
        success: true,
        cost,
        message: move_message,
    }
}

#[allow(dead_code)]
pub fn get_movement_description(from_elev: u8, to_elev: u8, terrain: &Terrain) -> String {
    let cost = calculate_movement_cost(from_elev, to_elev, terrain);

    if !terrain.passable {
        return "Impassable".to_string();
    }

    let elev_diff = to_elev as i32 - from_elev as i32;
    let direction = match elev_diff {
        0 => "flat",
        1..=i32::MAX => "uphill",
        _ => "downhill",
    };

    format!(
        "{} terrain, {} (cost: {:.1}x)",
        terrain.name_en, direction, cost
    )
}
