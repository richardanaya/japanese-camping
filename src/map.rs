use crate::terrain::{TerrainType, Tile};

pub const DEFAULT_MAP_WIDTH: usize = 160;
pub const DEFAULT_MAP_HEIGHT: usize = 80;
pub const MIN_MAP_WIDTH: usize = 80;
pub const MIN_MAP_HEIGHT: usize = 40;

#[derive(Debug, Clone)]
pub struct Map {
    pub tiles: Vec<Vec<Tile>>,
    pub seed: u32,
    pub width: usize,
    pub height: usize,
}

impl Map {
    #[allow(dead_code)]
    pub fn new() -> Self {
        let tiles =
            vec![vec![Tile::new(0, TerrainType::Ocean); DEFAULT_MAP_WIDTH]; DEFAULT_MAP_HEIGHT];
        Map {
            tiles,
            seed: 0,
            width: DEFAULT_MAP_WIDTH,
            height: DEFAULT_MAP_HEIGHT,
        }
    }

    pub fn generate(seed: u32, term_width: usize, term_height: usize) -> Self {
        use noise::{NoiseFn, Perlin};
        use rand::rngs::StdRng;
        use rand::{Rng, SeedableRng};

        let mut rng = StdRng::seed_from_u64(seed as u64);
        let perlin = Perlin::new(seed);

        // Calculate map size based on terminal size
        // Make it at least as big as the terminal, with some extra for scrolling
        // Cap at reasonable maximum to avoid performance issues
        let map_width = (term_width.max(MIN_MAP_WIDTH) * 2).min(300);
        let map_height = ((term_height.saturating_sub(5)).max(MIN_MAP_HEIGHT) * 2).min(200);

        let mut tiles = vec![vec![Tile::new(0, TerrainType::Ocean); map_width]; map_height];
        let mut elevations = vec![vec![0u8; map_width]; map_height];
        let mut moisture = vec![vec![0.0f32; map_width]; map_height];

        // Adjust frequency based on map size for consistent terrain features
        let frequency = 0.03;
        let octaves = 4;

        for y in 0..map_height {
            for x in 0..map_width {
                let nx = x as f64 * frequency;
                let ny = y as f64 * frequency;

                let mut elevation_val = 0.0;
                let mut amplitude = 1.0;
                let mut freq = 1.0;

                for _ in 0..octaves {
                    elevation_val += perlin.get([nx * freq, ny * freq]) * amplitude;
                    amplitude *= 0.5;
                    freq *= 2.0;
                }

                // Normalize to 0-10 range
                elevation_val = (elevation_val + 1.0) * 0.5; // 0-1
                elevation_val = elevation_val.powf(1.5); // Bias toward lower elevations
                let elevation = (elevation_val * 10.0).min(10.0) as u8;

                elevations[y][x] = elevation;
                moisture[y][x] = rng.random::<f32>() * 0.5 + 0.3; // Base moisture
            }
        }

        // Water flow simulation for rivers
        let mut rivers = vec![vec![false; map_width]; map_height];
        let mut river_sources = Vec::new();

        // Find high points that can be river sources
        for y in 1..map_height - 1 {
            for x in 1..map_width - 1 {
                if elevations[y][x] >= 5 && elevations[y][x] <= 8 {
                    // Check if it's a local high point
                    let mut is_high = true;
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            if dy == 0 && dx == 0 {
                                continue;
                            }
                            let ny = (y as i32 + dy) as usize;
                            let nx = (x as i32 + dx) as usize;
                            if ny < map_height
                                && nx < map_width
                                && elevations[ny][nx] > elevations[y][x]
                            {
                                is_high = false;
                                break;
                            }
                        }
                        if !is_high {
                            break;
                        }
                    }
                    if is_high && rng.random::<f32>() < 0.3 {
                        river_sources.push((x, y));
                    }
                }
            }
        }

        // Flow rivers downhill
        for (start_x, start_y) in river_sources {
            let mut x = start_x;
            let mut y = start_y;
            let mut path = Vec::new();

            while elevations[y][x] > 0 && path.len() < 100 {
                rivers[y][x] = true;
                moisture[y][x] = 1.0; // Rivers are wet
                path.push((x, y));

                // Find steepest descent
                let mut min_elev = elevations[y][x];
                let mut next_x = x;
                let mut next_y = y;

                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dy == 0 && dx == 0 {
                            continue;
                        }
                        let ny = (y as i32 + dy) as usize;
                        let nx = (x as i32 + dx) as usize;

                        if ny < map_height && nx < map_width {
                            if elevations[ny][nx] < min_elev {
                                min_elev = elevations[ny][nx];
                                next_x = nx;
                                next_y = ny;
                            }
                        }
                    }
                }

                if next_x == x && next_y == y {
                    break; // Local minimum (lake)
                }

                x = next_x;
                y = next_y;
            }
        }

        // Mark ocean tiles
        for y in 0..map_height {
            for x in 0..map_width {
                if elevations[y][x] == 0 {
                    moisture[y][x] = 1.0;
                }
            }
        }

        // Generate biome assignment
        for y in 0..map_height {
            for x in 0..map_width {
                let is_river = rivers[y][x];
                let elev = elevations[y][x];

                let terrain_type = if is_river && elev > 0 {
                    TerrainType::River
                } else {
                    let dist_to_river =
                        find_distance_to_river(x, y, &rivers, map_width, map_height);
                    if dist_to_river <= 3 {
                        moisture[y][x] = 0.9;
                    }

                    // Occasionally place special features
                    let is_special = rng.random::<f32>() < 0.02 && elev >= 2 && elev <= 8;

                    crate::terrain::terrain_from_elevation_and_moisture(
                        elev,
                        moisture[y][x],
                        false,
                        is_special,
                    )
                };

                tiles[y][x] = Tile::new(elev, terrain_type);
            }
        }

        // Add bridges across rivers
        for y in 1..map_height - 1 {
            for x in 1..map_width - 1 {
                if matches!(tiles[y][x].terrain_type, TerrainType::River) {
                    // Check if we need a bridge (every ~15-25 tiles)
                    if rng.random::<f32>() < 0.08 {
                        // Find path across
                        let mut bridge_placed = false;
                        for dx in -1..=1i32 {
                            for dy in -1..=1i32 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let nx = (x as i32 + dx) as usize;
                                let ny = (y as i32 + dy) as usize;
                                if ny < map_height && nx < map_width {
                                    if !matches!(
                                        tiles[ny][nx].terrain_type,
                                        TerrainType::River | TerrainType::Ocean
                                    ) {
                                        tiles[y][x] =
                                            Tile::new(tiles[y][x].elevation, TerrainType::Bridge);
                                        bridge_placed = true;
                                        break;
                                    }
                                }
                            }
                            if bridge_placed {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Ensure start position is accessible
        let mut start_x = map_width / 2;
        let mut start_y = map_height / 2;

        // Find suitable starting position (elevation 2-4, not water)
        let mut found = false;
        for y in 5..map_height - 5 {
            for x in 5..map_width - 5 {
                let elev = elevations[y][x];
                if elev >= 2
                    && elev <= 4
                    && !matches!(
                        tiles[y][x].terrain_type,
                        TerrainType::River | TerrainType::Ocean
                    )
                {
                    start_x = x;
                    start_y = y;
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
        }

        // Place path to start
        tiles[start_y][start_x] = Tile::new(tiles[start_y][start_x].elevation, TerrainType::Path);

        // Add some random paths connecting areas
        for _ in 0..15 {
            let px = rng.random_range(5..map_width - 5);
            let py = rng.random_range(5..map_height - 5);
            if !matches!(
                tiles[py][px].terrain_type,
                TerrainType::River | TerrainType::Ocean
            ) {
                tiles[py][px] = Tile::new(tiles[py][px].elevation, TerrainType::Path);
            }
        }

        Map {
            tiles,
            seed,
            width: map_width,
            height: map_height,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&Tile> {
        if x < self.width && y < self.height {
            Some(&self.tiles[y][x])
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Tile> {
        if x < self.width && y < self.height {
            Some(&mut self.tiles[y][x])
        } else {
            None
        }
    }

    pub fn is_valid_position(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
    }

    pub fn find_valid_spawn(&self) -> (usize, usize) {
        for y in 5..self.height - 5 {
            for x in 5..self.width - 5 {
                let tile = &self.tiles[y][x];
                if tile.elevation >= 2 && tile.elevation <= 4 && tile.terrain().passable {
                    return (x, y);
                }
            }
        }
        (self.width / 2, self.height / 2)
    }
}

fn find_distance_to_river(
    x: usize,
    y: usize,
    rivers: &[Vec<bool>],
    width: usize,
    height: usize,
) -> usize {
    let mut min_dist = usize::MAX;
    let search_radius = 5;

    for dy in 0..=search_radius * 2 {
        for dx in 0..=search_radius * 2 {
            let nx = x.saturating_add(dx).saturating_sub(search_radius);
            let ny = y.saturating_add(dy).saturating_sub(search_radius);

            if ny < height && nx < width && rivers[ny][nx] {
                let dist = ((nx as i32 - x as i32).abs() + (ny as i32 - y as i32).abs()) as usize;
                min_dist = min_dist.min(dist);
            }
        }
    }

    min_dist
}
