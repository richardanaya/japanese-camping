## Context

We are building a Japanese terrain explorer roguelike game from scratch using Rust. The game must simulate realistic movement through Japanese landscapes with terrain-aware physics. Players control an `@` symbol navigating procedurally generated worlds featuring mountains, bamboo forests, rice paddies, and villages.

**Technical Constraints:**
- Target: Modern terminals with 256-color support
- Libraries: ratatui (rendering), crossterm (input/events), noise (procedural generation), rand (randomness)
- Architecture: Single-threaded, event-driven game loop
- Map Size: 80×40 tiles (fits standard terminal)
- Performance: 60 FPS target for UI responsiveness

## Goals / Non-Goals

**Goals:**
- Procedural terrain generation with realistic elevation and water flow
- Terrain-aware movement physics (uphill = slow, downhill = fast)
- Full 256-color terminal rendering of Japanese biomes
- Functional roguelike game loop with player movement
- 12+ distinct Japanese terrain types with unique aesthetics

**Non-Goals:**
- Combat system or enemies
- Inventory or item management
- Save/load functionality (for this initial change)
- Sound or music
- Multiplayer or networking
- World persistence between sessions

## Decisions

### Map Generation: Perlin Noise with Water Flow Simulation

**Decision**: Use Perlin noise (from `noise` crate) for elevation generation, then simulate water flowing downhill to create rivers and coastlines.

**Rationale**: 
- Perlin noise creates organic, natural-looking terrain
- Water flow simulation ensures rivers always reach the ocean
- Elevation (0-10) determines terrain type and movement cost
- Simplex noise considered but Perlin has better Rust library support

**Alternative considered**: Cellular automata for caves - rejected as too complex for surface terrain

### Movement Physics: Cost-Based with Elevation Multipliers

**Decision**: Movement costs are multiplicative based on terrain type AND elevation change.

**Base Costs by Terrain:**
- Flat (path, village): 1.0×
- Forest (bamboo, cedar): 1.5×
- Mountain slope: 2.0×
- Snow: 2.5×
- River: 3.0× (must find bridge or ford)

**Elevation Multipliers:**
- Same level: 1.0×
- Downhill (-1 to -3 elevation): 0.5×, 0.3×, 0.2× (descending is fast)
- Uphill (+1 to +3 elevation): 3.0×, 5.0×, 8.0× (climbing is slow)

**Rationale**: Mimics real-world hiking physics. Descending is easy but risky. Uphill is exhausting.

**Alternative considered**: Flat movement costs - rejected as loses core gameplay differentiation

### Rendering: Ratatui with Custom Color Palette

**Decision**: Use ratatui's `Span` and `Style` with 256-color ANSI codes. Custom palette maps terrain types to specific colors.

**Palette Strategy**:
- Colors 22-46: Greens (bamboo, cedar, rice paddies)
- Colors 94, 242, 246-255: Grays/whites (mountains, snow)
- Colors 166-178: Browns/golds (autumn, villages, fields)
- Colors 17-33: Blues (water, ocean)
- Colors 213-219: Pinks (cherry blossoms)

**Rationale**: 
- Ratatui handles terminal abstraction and resize events
- 256 colors provide enough range for distinct biomes
- True color (24-bit) considered but not universally supported

**Alternative considered**: Manual ANSI escape codes - rejected as too error-prone

### Architecture: Component-Based with Clear Module Separation

**Modules:**
```
src/
├── main.rs          # Entry point, app initialization
├── app.rs           # Game state, update loop coordination
├── map.rs           # Grid, tile storage, coordinate system
├── terrain.rs       # TerrainType enum, movement costs, colors
├── generator.rs     # Procedural generation (noise, water flow)
├── player.rs        # Player state, position, stamina
├── movement.rs      # Movement logic, cost calculation
├── render.rs        # Rendering widgets, color mapping
└── input.rs         # Input handling, key mapping
```

**Rationale**: Clear separation allows testing individual components. Map doesn't know about rendering. Movement doesn't know about input.

**Alternative considered**: Single-file prototype - rejected as harder to maintain

### Input: Vim-Style Movement Keys

**Decision**: `h/j/k/l` for movement (left/down/up/right), `q` to quit, `r` to rest.

**Rationale**: 
- Standard roguelike convention
- Works on all keyboards without arrow key issues
- Allows diagonal movement with `y/u/b/n` in future

**Alternative considered**: Arrow keys - rejected as less "roguelike authentic"

## Risks / Trade-offs

**[Risk] Terminal compatibility varies**
→ Mitigation: Test on common terminals (iTerm2, Windows Terminal, GNOME Terminal). Provide fallback to 16 colors if 256 not detected.

**[Risk] Procedural generation creates unwinnable maps**
→ Mitigation: Ensure start position is always on accessible terrain (elevation 2-4). Rivers have bridges every 20 tiles minimum.

**[Risk] Performance degrades with complex terrain calculations**
→ Mitigation: Pre-calculate movement costs at map generation. Use simple lookups during gameplay.

**[Trade-off] 80×40 map feels small**
→ Accepted: Full world exploration can come later. Focus on dense, interesting terrain rather than vast empty spaces.

**[Trade-off] No persistence means no long-term progression**
→ Accepted: Each session is a fresh exploration. Save/load is explicitly out of scope for this change.

## Migration Plan

Not applicable - this is initial implementation with no existing code to migrate.

## Open Questions

1. Should the game show a "world seed" so players can replay the same map?
2. How should we handle terminal resize during gameplay - pause, clamp, or scroll?
3. Should descending mountains have a slip chance (random unwanted movement)?

**Recommendation**: 
- Q1: Yes, display seed in UI for replayability
- Q2: Clamp viewport, maintain player centered when possible
- Q3: Not in this change - keep movement deterministic
