## ADDED Requirements

### Requirement: 256-color terminal support detection
The system SHALL detect terminal capabilities and use 256-color mode when available.

#### Scenario: Terminal capability detection
- **WHEN** the game starts
- **THEN** the system SHALL detect if the terminal supports 256 colors
- **AND** use 256-color palette if supported
- **AND** fall back to 16-color palette if not supported

### Requirement: Terrain color palette mapping
The system SHALL map each terrain type to specific ANSI 256-color codes.

#### Scenario: Mountain terrain colors
- **WHEN** rendering a snow cap tile
- **THEN** the system SHALL use color 15 (white)

- **WHEN** rendering a rocky slope tile
- **THEN** the system SHALL use colors 94 (purple-gray) or 242 (gray)

- **WHEN** rendering a mountain side tile
- **THEN** the system SHALL use colors 58 (olive) or 100 (dark olive)

#### Scenario: Forest terrain colors
- **WHEN** rendering a bamboo forest tile
- **THEN** the system SHALL use colors 28, 34, 40, or 46 (spring greens)

- **WHEN** rendering a cedar forest tile
- **THEN** the system SHALL use colors 22 or 28 (deep forest green)

- **WHEN** rendering an autumn forest tile
- **THEN** the system SHALL use colors 166, 172, or 178 (oranges/reds)

- **WHEN** rendering a cherry blossom tile
- **THEN** the system SHALL use colors 213 or 219 (pink/white)

#### Scenario: Lowland terrain colors
- **WHEN** rendering a rice paddy tile
- **THEN** the system SHALL use colors 23-27 (blue-green)

- **WHEN** rendering a field tile
- **THEN** the system SHALL use colors 142 or 148 (golden/yellow)

- **WHEN** rendering a path tile
- **THEN** the system SHALL use colors 248-250 (earth tones)

- **WHEN** rendering a village tile
- **THEN** the system SHALL use colors 166-172 (wood), 196 (vermillion)

#### Scenario: Water terrain colors
- **WHEN** rendering an ocean tile
- **THEN** the system SHALL use colors 17-21 (deep blue)

- **WHEN** rendering a river tile
- **THEN** the system SHALL use colors 26-33 (cyan/teal)

- **WHEN** rendering a marsh tile
- **THEN** the system SHALL use colors 65 or 71 (swamp green)

### Requirement: Terrain symbol rendering
The system SHALL render each terrain type with a distinct Unicode symbol.

#### Scenario: Terrain symbols
- **WHEN** rendering a snow cap
- **THEN** the symbol SHALL be ▲

- **WHEN** rendering a rocky slope
- **THEN** the symbol SHALL be ^

- **WHEN** rendering bamboo forest
- **THEN** the symbol SHALL be ║

- **WHEN** rendering cedar forest
- **THEN** the symbol SHALL be ♣

- **WHEN** rendering rice paddy
- **THEN** the symbol SHALL be ░

- **WHEN** rendering a path
- **THEN** the symbol SHALL be ·

- **WHEN** rendering a village
- **THEN** the symbol SHALL be ⌂

- **WHEN** rendering ocean
- **THEN** the symbol SHALL be ▓

- **WHEN** rendering a river
- **THEN** the symbol SHALL be ≈

- **WHEN** rendering a bridge
- **THEN** the symbol SHALL be =

- **WHEN** rendering an onsen
- **THEN** the symbol SHALL be ◎

- **WHEN** rendering a torii gate
- **THEN** the symbol SHALL be ⛩

### Requirement: Player symbol rendering
The system SHALL render the player as an @ symbol centered on the map viewport.

#### Scenario: Player symbol on terrain
- **WHEN** the player is at position (x, y)
- **THEN** that tile SHALL display @ instead of terrain symbol
- **AND** the @ SHALL be colored white (15) or yellow (220) for visibility

### Requirement: Full-screen terminal UI
The system SHALL use the full terminal window for rendering via ratatui.

#### Scenario: UI layout
- **WHEN** the game is running
- **THEN** the screen SHALL be divided into:
  - Map view (top 70% of screen)
  - Status bar (bottom 30% of screen)

#### Scenario: Status bar information
- **WHEN** rendering the status bar
- **THEN** it SHALL display:
  - Current location name and terrain type
  - Current elevation in meters
  - Stamina bar (visual representation)
  - Movement cost multiplier
  - Available commands
  - Last action message

### Requirement: Map viewport with scrolling
The system SHALL display a viewport of the map centered on the player.

#### Scenario: Viewport rendering
- **WHEN** the player moves
- **THEN** the viewport SHALL scroll to keep the player centered
- **AND** viewport size SHALL adapt to terminal dimensions

#### Scenario: Viewport boundaries
- **WHEN** the player is near map edge
- **THEN** the viewport SHALL clamp to map boundaries
- **AND** the player SHALL not be centered if near edge
