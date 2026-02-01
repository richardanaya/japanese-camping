## 1. Project Setup

- [x] 1.1 Create Cargo.toml with dependencies (crossterm, ratatui, rand, noise)
- [x] 1.2 Create src/ directory structure with module files
- [x] 1.3 Create main.rs entry point with basic ratatui setup
- [x] 1.4 Implement terminal initialization and cleanup (raw mode, alternate screen)
- [x] 1.5 Test basic full-screen rendering works

## 2. Core Data Structures

- [x] 2.1 Define TerrainType enum with all 12+ Japanese terrain variants
- [x] 2.2 Implement Terrain struct with symbol, color, movement cost, Japanese name
- [x] 2.3 Create terrain registry with lookup by TerrainType
- [x] 2.4 Define Tile struct with elevation (u8) and terrain type
- [x] 2.5 Define Map struct with 80×40 grid of Tiles
- [x] 2.6 Implement Map coordinate bounds checking

## 3. Terrain Generation

- [x] 3.1 Integrate noise crate and implement Perlin noise generation
- [x] 3.2 Create elevation map (0-10) from noise with configurable seed
- [x] 3.3 Implement water flow simulation for river generation
- [x] 3.4 Create river pathfinding along steepest descent
- [x] 3.5 Implement lake formation in elevation basins
- [x] 3.6 Create biome assignment based on elevation ranges
- [x] 3.7 Implement moisture-based biome variation (near rivers)
- [x] 3.8 Add bridge generation across rivers (max 20 tile spacing)
- [x] 3.9 Ensure start position is always on accessible terrain (elevation 2-4)

## 4. Movement Physics

- [x] 4.1 Implement base movement cost lookup by terrain type
- [x] 4.2 Create elevation change calculator (current vs destination)
- [x] 4.3 Implement elevation multiplier calculation (uphill/downhill costs)
- [x] 4.4 Create total movement cost calculation (base × elevation)
- [x] 4.5 Implement impassable terrain detection (ocean, unbridged rivers)
- [x] 4.6 Add movement blocking with appropriate Japanese flavor messages
- [x] 4.7 Test movement cost calculations match spec examples

## 5. Player System

- [x] 5.1 Create Player struct with position (x, y), stamina (0-100)
- [x] 5.2 Implement stamina consumption on movement (cost-based)
- [x] 5.3 Add stamina regeneration on rest ('r' key, +10 per turn)
- [x] 5.4 Implement stamina cap at 100 maximum
- [x] 5.5 Add player spawn logic at valid starting location
- [x] 5.6 Create current location info (terrain name, elevation in meters)

## 6. 256-Color Rendering

- [x] 6.1 Implement ANSI 256-color palette mapping for all terrain types
- [x] 6.2 Create terrain symbol mapping (▲, ^, ║, ♣, etc.)
- [x] 6.3 Build ratatui widget for map rendering with proper colors
- [x] 6.4 Implement player '@' symbol rendering (white/yellow, centered)
- [x] 6.5 Add viewport system centered on player position
- [x] 6.6 Implement viewport clamping at map boundaries
- [x] 6.7 Handle terminal resize events and adjust viewport
- [ ] 6.8 Add 16-color fallback mode for unsupported terminals

## 7. Game Loop and Input

- [x] 7.1 Implement crossterm event-driven game loop (60 FPS target)
- [x] 7.2 Add vim-style movement key handling (h/j/k/l)
- [x] 7.3 Implement 'q' quit command with graceful terminal restore
- [x] 7.4 Add 'r' rest command with stamina regeneration
- [x] 7.5 Implement turn counter increment on every action
- [x] 7.6 Add Ctrl+C signal handling for clean shutdown
- [x] 7.7 Create turn processing pipeline (input → validation → update → render)

## 8. UI and Status Display

- [x] 8.1 Create status bar widget with ratatui layout
- [x] 8.2 Display current location (Japanese terrain name + romaji)
- [x] 8.3 Add elevation display in meters (elevation × 100m)
- [x] 8.4 Implement visual stamina bar (ASCII/progress indicator)
- [x] 8.5 Display current movement cost multiplier
- [x] 8.6 Add command reference (h/j/k/l move, r rest, q quit)
- [x] 8.7 Show last action message area (movement blocked, resting, etc.)
- [x] 8.8 Display world seed for replayability

## 9. Integration and Polish

- [x] 9.1 Wire all modules together in app.rs
- [x] 9.2 Implement game state management (player, map, turn, seed)
- [x] 9.3 Add map generation on game start with random seed
- [x] 9.4 Test complete game loop (move, rest, quit)
- [x] 9.5 Verify all 12+ terrain types render correctly
- [x] 9.6 Test movement physics on various terrain combinations
- [x] 9.7 Add Japanese flavor text for various actions
- [ ] 9.8 Performance test: maintain 60 FPS during gameplay

## 10. Testing and Validation

- [x] 10.1 Unit test terrain registry lookups
- [x] 10.2 Test movement cost calculations
- [x] 10.3 Verify map generation reproducibility with seed
- [x] 10.4 Test all terrain type rendering
- [x] 10.5 Validate all spec scenarios pass
- [ ] 10.6 Manual playtest: ensure no unwinnable maps generated
- [ ] 10.7 Terminal compatibility test (iTerm2, Windows Terminal, GNOME Terminal)
