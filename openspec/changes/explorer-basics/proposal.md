## Why

We need to create the foundational systems for a Japanese terrain explorer roguelike that simulates realistic movement through Japanese landscapes. The core gameplay loop depends on terrain-aware movement physics, procedural generation, and 256-color terminal rendering. Without these basics, the game cannot exist.

## What Changes

- **terrain-generation**: Procedural Japanese landscape generation using noise algorithms with elevation, rivers, and biomes
- **movement-physics**: Terrain-aware movement system where climbing mountains is slow (3x cost), descending is fast (0.5x cost), and different terrains have distinct movement costs
- **256-color-rendering**: Full terminal rendering engine using ANSI 256-color palette to display Japanese terrain aesthetics (bamboo forests, rice paddies, mountains, etc.)
- **roguelike-engine**: Core game loop with player as @ symbol, turn-based movement, and terminal UI via ratatui/crossterm
- **japanese-biomes**: 12+ distinct Japanese terrain types with appropriate symbols, colors, and movement characteristics

## Capabilities

### New Capabilities
- `terrain-generation`: Procedural map generation with Perlin noise for elevation, water flow simulation for rivers, and biome assignment based on elevation and moisture
- `movement-physics`: Physics-based movement costs that vary by terrain type and elevation change, with stamina consumption
- `terminal-rendering`: 256-color ANSI terminal rendering engine using ratatui with Japanese terrain aesthetics
- `game-loop`: Full-screen roguelike game loop with crossterm input handling, turn processing, and state management
- `japanese-terrain-types`: Registry of Japanese biomes (bamboo forest, cedar forest, rice paddy, mountain, onsen, village, etc.) with symbols and colors

### Modified Capabilities
- (none - this is a new project)

## Impact

- New Rust project with dependencies: crossterm, ratatui, rand, noise
- Cross-platform terminal application (Linux, macOS, Windows)
- Requires 256-color terminal support
- No breaking changes (initial implementation)
