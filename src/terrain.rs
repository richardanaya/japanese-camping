use ratatui::style::Color;

/// Approximate RGB values for common 256-color palette indices
fn indexed_to_rgb(index: u8) -> (u8, u8, u8) {
    match index {
        // Grayscale (232-255)
        248 => (168, 168, 168),
        242 => (138, 138, 138),

        // Greens (22-46)
        22 => (0, 95, 0),
        28 => (0, 135, 0),
        34 => (0, 175, 0),
        40 => (0, 215, 0),
        46 => (0, 255, 0),

        // Blues for water (17-33)
        17 => (0, 0, 95),
        21 => (0, 0, 175),
        23 => (0, 95, 95),
        26 => (0, 135, 135),
        33 => (0, 215, 215),

        // Browns/tans (130-187)
        142 => (175, 215, 0),
        148 => (215, 255, 0),
        166 => (215, 95, 0),
        172 => (215, 135, 0),
        178 => (215, 175, 0),
        180 => (215, 175, 95),
        187 => (215, 215, 175),

        // Olive greens (58-100)
        58 => (95, 135, 0),
        65 => (95, 175, 95),
        71 => (95, 215, 135),
        100 => (135, 135, 0),

        // Pinks (213-219)
        213 => (255, 135, 255),
        219 => (255, 215, 255),

        // Reds/vermillion (196)
        196 => (255, 0, 0),

        _ => (128, 128, 128), // Default gray
    }
}

/// Add slight random variation to RGB color (±variation)
pub fn vary_color(base_r: u8, base_g: u8, base_b: u8, variation: u8) -> Color {
    use rand::Rng;
    let mut rng = rand::rng();

    let mut vary = |component: u8| -> u8 {
        let delta = rng.random_range(0..=variation * 2) as i16 - variation as i16;
        let result = component as i16 + delta;
        result.clamp(0, 255) as u8
    };

    Color::Rgb(vary(base_r), vary(base_g), vary(base_b))
}

/// Get a color with micro-randomization for natural variation
pub fn get_varied_color(color: Color) -> Color {
    match color {
        Color::Indexed(idx) => {
            let (r, g, b) = indexed_to_rgb(idx);
            // Use small variation (±8) for subtle effect
            vary_color(r, g, b, 8)
        }
        Color::Rgb(r, g, b) => vary_color(r, g, b, 8),
        Color::White => vary_color(255, 255, 255, 10),
        Color::Black => vary_color(0, 0, 0, 5),
        _ => color,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum TerrainType {
    // Mountains
    SnowCap,
    RockySlope,
    MountainSide,
    MountainPass,
    // Forests
    BambooForest,
    CedarForest,
    AutumnForest,
    CherryBlossom,
    // Lowlands
    RicePaddy,
    Field,
    Path,
    Village,
    // Water
    Ocean,
    River,
    Marsh,
    // Special
    Onsen,
    Torii,
    Bridge,
}

pub struct Terrain {
    #[allow(dead_code)]
    pub terrain_type: TerrainType,
    pub symbol: char,
    pub color: Color,
    pub name_ja: &'static str,
    pub name_en: &'static str,
    pub base_movement_cost: f32,
    pub passable: bool,
}

impl Terrain {
    pub fn new(terrain_type: TerrainType) -> Self {
        match terrain_type {
            // Mountains
            TerrainType::SnowCap => Terrain {
                terrain_type,
                symbol: '▲',
                color: Color::White,
                name_ja: "雪嶺",
                name_en: "Snow Cap",
                base_movement_cost: 2.5,
                passable: true,
            },
            TerrainType::RockySlope => Terrain {
                terrain_type,
                symbol: '^',
                color: Color::Indexed(242),
                name_ja: "岩場",
                name_en: "Rocky Slope",
                base_movement_cost: 2.0,
                passable: true,
            },
            TerrainType::MountainSide => Terrain {
                terrain_type,
                symbol: '▲',
                color: Color::Indexed(100),
                name_ja: "山腹",
                name_en: "Mountain Side",
                base_movement_cost: 2.0,
                passable: true,
            },
            TerrainType::MountainPass => Terrain {
                terrain_type,
                symbol: '~',
                color: Color::Indexed(180),
                name_ja: "峠",
                name_en: "Mountain Pass",
                base_movement_cost: 1.2,
                passable: true,
            },
            // Forests
            TerrainType::BambooForest => Terrain {
                terrain_type,
                symbol: '║',
                color: Color::Indexed(28),
                name_ja: "竹林",
                name_en: "Bamboo Forest",
                base_movement_cost: 1.5,
                passable: true,
            },
            TerrainType::CedarForest => Terrain {
                terrain_type,
                symbol: '♣',
                color: Color::Indexed(22),
                name_ja: "杉林",
                name_en: "Cedar Forest",
                base_movement_cost: 1.5,
                passable: true,
            },
            TerrainType::AutumnForest => Terrain {
                terrain_type,
                symbol: '♠',
                color: Color::Indexed(166),
                name_ja: "紅葉",
                name_en: "Autumn Forest",
                base_movement_cost: 1.5,
                passable: true,
            },
            TerrainType::CherryBlossom => Terrain {
                terrain_type,
                symbol: '•',
                color: Color::Indexed(213),
                name_ja: "桜",
                name_en: "Cherry Blossom",
                base_movement_cost: 1.0,
                passable: true,
            },
            // Lowlands
            TerrainType::RicePaddy => Terrain {
                terrain_type,
                symbol: '░',
                color: Color::Indexed(23),
                name_ja: "水田",
                name_en: "Rice Paddy",
                base_movement_cost: 1.8,
                passable: true,
            },
            TerrainType::Field => Terrain {
                terrain_type,
                symbol: '▒',
                color: Color::Indexed(142),
                name_ja: "畑",
                name_en: "Field",
                base_movement_cost: 1.2,
                passable: true,
            },
            TerrainType::Path => Terrain {
                terrain_type,
                symbol: '·',
                color: Color::Indexed(248),
                name_ja: "道",
                name_en: "Path",
                base_movement_cost: 1.0,
                passable: true,
            },
            TerrainType::Village => Terrain {
                terrain_type,
                symbol: '⌂',
                color: Color::Indexed(172),
                name_ja: "村",
                name_en: "Village",
                base_movement_cost: 1.0,
                passable: true,
            },
            // Water
            TerrainType::Ocean => Terrain {
                terrain_type,
                symbol: '▓',
                color: Color::Indexed(17),
                name_ja: "海",
                name_en: "Ocean",
                base_movement_cost: 0.0,
                passable: false,
            },
            TerrainType::River => Terrain {
                terrain_type,
                symbol: '~',
                color: Color::Indexed(26),
                name_ja: "川",
                name_en: "River",
                base_movement_cost: 0.0,
                passable: false,
            },
            TerrainType::Marsh => Terrain {
                terrain_type,
                symbol: '≋',
                color: Color::Indexed(65),
                name_ja: "沼",
                name_en: "Marsh",
                base_movement_cost: 2.5,
                passable: true,
            },
            // Special
            TerrainType::Onsen => Terrain {
                terrain_type,
                symbol: '◎',
                color: Color::Indexed(248),
                name_ja: "温泉",
                name_en: "Hot Spring",
                base_movement_cost: 1.0,
                passable: true,
            },
            TerrainType::Torii => Terrain {
                terrain_type,
                symbol: '⛩',
                color: Color::Indexed(196),
                name_ja: "鳥居",
                name_en: "Torii Gate",
                base_movement_cost: 1.0,
                passable: true,
            },
            TerrainType::Bridge => Terrain {
                terrain_type,
                symbol: '=',
                color: Color::Indexed(172),
                name_ja: "橋",
                name_en: "Bridge",
                base_movement_cost: 1.0,
                passable: true,
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Tile {
    pub elevation: u8,
    pub terrain_type: TerrainType,
    pub varied_color: Option<Color>, // Fixed color variation for non-water tiles
}

impl Tile {
    pub fn new(elevation: u8, terrain_type: TerrainType) -> Self {
        // Generate varied color for non-water tiles (fixed at generation time)
        let varied_color = if Self::is_water(terrain_type) {
            None // Water tiles will use real-time variation
        } else {
            let terrain = Terrain::new(terrain_type);
            Some(get_varied_color(terrain.color))
        };

        Tile {
            elevation,
            terrain_type,
            varied_color,
        }
    }

    pub fn terrain(&self) -> Terrain {
        Terrain::new(self.terrain_type)
    }

    /// Check if this is a water tile that should shimmer
    fn is_water(terrain_type: TerrainType) -> bool {
        matches!(terrain_type, TerrainType::Ocean | TerrainType::River)
    }

    /// Get the color to render - uses pre-computed varied color for non-water,
    /// or generates real-time variation for water
    pub fn render_color(&self) -> Color {
        if Self::is_water(self.terrain_type) {
            // Water tiles get real-time variation for shimmering effect
            let terrain = self.terrain();
            get_varied_color(terrain.color)
        } else {
            // Non-water tiles use fixed variation from generation
            self.varied_color.unwrap_or_else(|| {
                let terrain = self.terrain();
                terrain.color
            })
        }
    }
}

pub fn terrain_from_elevation_and_moisture(
    elevation: u8,
    moisture: f32,
    is_path: bool,
    is_special: bool,
) -> TerrainType {
    if is_path {
        return TerrainType::Path;
    }

    if is_special {
        // Special locations like shrines, onsen
        if elevation >= 4 && moisture > 0.5 {
            return TerrainType::Onsen;
        }
        if elevation >= 3 && elevation <= 6 && moisture > 0.3 {
            return TerrainType::Torii;
        }
    }

    match elevation {
        0 => TerrainType::Ocean,
        1 => {
            if moisture > 0.7 {
                TerrainType::Marsh
            } else {
                TerrainType::Field
            }
        }
        2 => {
            if moisture > 0.6 {
                TerrainType::RicePaddy
            } else {
                TerrainType::Field
            }
        }
        3..=4 => {
            if moisture > 0.5 {
                TerrainType::BambooForest
            } else {
                TerrainType::CedarForest
            }
        }
        5..=6 => TerrainType::MountainSide,
        7..=8 => TerrainType::RockySlope,
        9..=10 => TerrainType::SnowCap,
        _ => TerrainType::Field,
    }
}
