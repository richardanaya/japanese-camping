## ADDED Requirements

### Requirement: Map grid with elevation and terrain data
The system SHALL store a grid of tiles where each tile contains elevation (0-10) and terrain type information.

#### Scenario: Accessing tile data
- **WHEN** the game requests tile data at coordinates (x, y)
- **THEN** the system SHALL return the elevation value and terrain type for that tile

#### Scenario: Grid bounds checking
- **WHEN** coordinates are outside the map boundaries
- **THEN** the system SHALL return an error or boundary terrain type

### Requirement: Procedural elevation generation using Perlin noise
The system SHALL generate elevation values using Perlin noise with configurable parameters (frequency, octaves, persistence).

#### Scenario: Generating a new map
- **WHEN** the system generates a new world
- **THEN** elevation values SHALL range from 0 (ocean) to 10 (snow peaks)
- **AND** elevation transitions SHALL be smooth and organic

#### Scenario: Reproducible generation with seed
- **WHEN** the system generates a world with a specific seed
- **THEN** the same seed SHALL always produce identical elevation maps

### Requirement: Water flow simulation for rivers and coastlines
The system SHALL simulate water flowing from high elevation to low elevation, creating rivers and lakes.

#### Scenario: River formation
- **WHEN** water flows across the elevation map
- **THEN** rivers SHALL form along paths of steepest descent
- **AND** rivers SHALL terminate at elevation 0 (coastline/ocean)

#### Scenario: Lake formation
- **WHEN** water flows into local elevation minima (basins)
- **THEN** the system SHALL create lakes at those locations
- **AND** lake size SHALL depend on basin capacity

### Requirement: Biome assignment based on elevation and moisture
The system SHALL assign terrain types (biomes) based on elevation ranges and proximity to water.

#### Scenario: Elevation-based biome assignment
- **WHEN** the system assigns biomes to tiles
- **THEN** ocean (0) SHALL be water
- **AND** low elevation (1-2) SHALL be plains or rice paddies
- **AND** mid elevation (3-5) SHALL be forests
- **AND** high elevation (6-8) SHALL be mountain slopes
- **AND** peak elevation (9-10) SHALL be snow/rock

#### Scenario: Moisture-based variation
- **WHEN** tiles are near rivers or in low areas
- **THEN** the system SHALL favor wet biomes (rice paddies, marshes)
- **AND** dry areas SHALL favor cedar forests and rocky terrain

### Requirement: Bridge generation across rivers
The system SHALL generate bridges across rivers to ensure map connectivity.

#### Scenario: Bridge placement
- **WHEN** the system detects a river tile
- **THEN** bridges SHALL be placed at intervals of maximum 20 tiles
- **AND** bridges SHALL connect traversable terrain on both sides

#### Scenario: Bridge connectivity
- **WHEN** a bridge exists at location (x, y)
- **THEN** movement across that tile SHALL be possible
- **AND** the bridge SHALL have normal movement cost (1.0×)
