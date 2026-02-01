## ADDED Requirements

### Requirement: Base movement cost by terrain type
The system SHALL calculate base movement cost multipliers based on the terrain type of the destination tile.

#### Scenario: Moving onto different terrain types
- **WHEN** the player moves onto a path or village tile
- **THEN** the base movement cost SHALL be 1.0×

- **WHEN** the player moves onto a forest tile (bamboo, cedar)
- **THEN** the base movement cost SHALL be 1.5×

- **WHEN** the player moves onto a mountain slope tile
- **THEN** the base movement cost SHALL be 2.0×

- **WHEN** the player moves onto a snow tile
- **THEN** the base movement cost SHALL be 2.5×

- **WHEN** the player moves onto a river tile without a bridge
- **THEN** movement SHALL be blocked or cost SHALL be 3.0×

### Requirement: Elevation change multipliers
The system SHALL apply additional movement cost multipliers based on elevation change between current and destination tiles.

#### Scenario: Moving on flat terrain
- **WHEN** the player moves to a tile with the same elevation
- **THEN** the elevation multiplier SHALL be 1.0×

#### Scenario: Descending terrain
- **WHEN** the player descends 1 elevation level
- **THEN** the elevation multiplier SHALL be 0.5×

- **WHEN** the player descends 2 elevation levels
- **THEN** the elevation multiplier SHALL be 0.3×

- **WHEN** the player descends 3 or more elevation levels
- **THEN** the elevation multiplier SHALL be 0.2×

#### Scenario: Ascending terrain
- **WHEN** the player ascends 1 elevation level
- **THEN** the elevation multiplier SHALL be 3.0×

- **WHEN** the player ascends 2 elevation levels
- **THEN** the elevation multiplier SHALL be 5.0×

- **WHEN** the player ascends 3 or more elevation levels
- **THEN** the elevation multiplier SHALL be 8.0×

### Requirement: Total movement cost calculation
The system SHALL calculate total movement cost by multiplying base terrain cost by elevation change multiplier.

#### Scenario: Combined cost calculation
- **WHEN** the player moves from forest (elevation 4) to mountain slope (elevation 5)
- **THEN** base cost SHALL be 2.0× (mountain)
- **AND** elevation multiplier SHALL be 3.0× (up 1 level)
- **AND** total cost SHALL be 6.0× (2.0 × 3.0)

### Requirement: Stamina consumption on movement
The system SHALL consume player stamina based on total movement cost.

#### Scenario: Normal movement
- **WHEN** the player moves with total cost of 1.0×
- **THEN** stamina SHALL decrease by 1 point

#### Scenario: Difficult movement
- **WHEN** the player moves with total cost of 6.0×
- **THEN** stamina SHALL decrease by 6 points

#### Scenario: Restoring stamina
- **WHEN** the player presses the rest key ('r')
- **THEN** stamina SHALL regenerate by 10 points per turn
- **AND** stamina SHALL not exceed maximum of 100 points

### Requirement: Impassable terrain detection
The system SHALL prevent movement onto impassable terrain types.

#### Scenario: Ocean impassable
- **WHEN** the player attempts to move onto ocean tile (elevation 0)
- **THEN** the system SHALL block the movement
- **AND** display a message: "The sea stretches endlessly before you..."

#### Scenario: Unbridged river impassable
- **WHEN** the player attempts to move onto a river tile without a bridge
- **THEN** the system SHALL block the movement
- **AND** display a message: "The river flows too swiftly to cross here..."
