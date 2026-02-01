## ADDED Requirements

### Requirement: Mountain terrain types
The system SHALL implement mountain terrain types with appropriate elevation, symbols, and movement costs.

#### Scenario: Snow cap terrain
- **WHEN** the system generates terrain at elevation 9-10
- **THEN** the terrain type SHALL be Snow Cap
- **AND** the symbol SHALL be ▲
- **AND** the color SHALL be 15 (white)
- **AND** the base movement cost SHALL be 2.5×
- **AND** the Japanese name SHALL be displayed as "雪嶺"

#### Scenario: Rocky slope terrain
- **WHEN** the system generates steep terrain at elevation 7-8
- **THEN** the terrain type SHALL be Rocky Slope
- **AND** the symbol SHALL be ^
- **AND** the color SHALL be 94 or 242 (gray)
- **AND** the base movement cost SHALL be 2.0×
- **AND** the Japanese name SHALL be displayed as "岩場"

#### Scenario: Mountain side terrain
- **WHEN** the system generates moderate slope at elevation 5-6
- **THEN** the terrain type SHALL be Mountain Side
- **AND** the symbol SHALL be ▲
- **AND** the color SHALL be 58 or 100 (olive green)
- **AND** the base movement cost SHALL be 2.0×
- **AND** the Japanese name SHALL be displayed as "山腹"

#### Scenario: Mountain pass terrain
- **WHEN** the system generates low elevation passage between peaks
- **THEN** the terrain type SHALL be Mountain Pass
- **AND** the symbol SHALL be ≋
- **AND** the color SHALL be 180 or 187 (tan/beige)
- **AND** the base movement cost SHALL be 1.2×
- **AND** the Japanese name SHALL be displayed as "峠"

### Requirement: Forest terrain types
The system SHALL implement forest terrain types representing Japanese woodland ecosystems.

#### Scenario: Bamboo forest terrain
- **WHEN** the system generates forest in low-mid elevation with high moisture
- **THEN** the terrain type SHALL be Bamboo Forest
- **AND** the symbol SHALL be ║
- **AND** the color SHALL be 28, 34, 40, or 46 (spring green)
- **AND** the base movement cost SHALL be 1.5×
- **AND** the Japanese name SHALL be displayed as "竹林"

#### Scenario: Cedar forest terrain
- **WHEN** the system generates forest in mid elevation
- **THEN** the terrain type SHALL be Cedar Forest
- **AND** the symbol SHALL be ♣
- **AND** the color SHALL be 22 or 28 (deep forest green)
- **AND** the base movement cost SHALL be 1.5×
- **AND** the Japanese name SHALL be displayed as "杉林"

#### Scenario: Autumn forest terrain
- **WHEN** the system generates deciduous forest (seasonal variant)
- **THEN** the terrain type SHALL be Autumn Forest
- **AND** the symbol SHALL be ♠
- **AND** the color SHALL be 166, 172, or 178 (orange/red)
- **AND** the base movement cost SHALL be 1.5×
- **AND** the Japanese name SHALL be displayed as "紅葉"

### Requirement: Lowland terrain types
The system SHALL implement lowland terrain types representing Japanese agricultural and settlement areas.

#### Scenario: Rice paddy terrain
- **WHEN** the system generates flat lowland with high moisture
- **THEN** the terrain type SHALL be Rice Paddy
- **AND** the symbol SHALL be ░
- **AND** the color SHALL be 23-27 (blue-green, flooded appearance)
- **AND** the base movement cost SHALL be 1.8×
- **AND** the Japanese name SHALL be displayed as "水田"

#### Scenario: Field terrain
- **WHEN** the system generates flat lowland with dry conditions
- **THEN** the terrain type SHALL be Field
- **AND** the symbol SHALL be ▒
- **AND** the color SHALL be 142 or 148 (golden/yellow)
- **AND** the base movement cost SHALL be 1.2×
- **AND** the Japanese name SHALL be displayed as "畑"

#### Scenario: Path terrain
- **WHEN** the system generates connecting routes between locations
- **THEN** the terrain type SHALL be Path
- **AND** the symbol SHALL be ·
- **AND** the color SHALL be 248-250 (earth tones)
- **AND** the base movement cost SHALL be 1.0×
- **AND** the Japanese name SHALL be displayed as "道"

#### Scenario: Village terrain
- **WHEN** the system generates settlement areas
- **THEN** the terrain type SHALL be Village
- **AND** the symbol SHALL be ⌂
- **AND** the color SHALL be 166-172 (wood), 196 (vermillion accents)
- **AND** the base movement cost SHALL be 1.0×
- **AND** the Japanese name SHALL be displayed as "村"
- **AND** the player SHALL be able to rest without stamina cost

### Requirement: Water terrain types
The system SHALL implement water terrain types representing Japanese aquatic environments.

#### Scenario: Ocean terrain
- **WHEN** the system generates elevation 0
- **THEN** the terrain type SHALL be Ocean
- **AND** the symbol SHALL be ▓
- **AND** the color SHALL be 17-21 (deep blue)
- **AND** movement SHALL be blocked (impassable)
- **AND** the Japanese name SHALL be displayed as "海"

#### Scenario: River terrain
- **WHEN** the system generates water flow channels
- **THEN** the terrain type SHALL be River
- **AND** the symbol SHALL be ≈
- **AND** the color SHALL be 26-33 (cyan/teal)
- **AND** movement SHALL be blocked without a bridge
- **AND** the Japanese name SHALL be displayed as "川"

#### Scenario: Marsh terrain
- **WHEN** the system generates wetland areas
- **THEN** the terrain type SHALL be Marsh
- **AND** the symbol SHALL be ≋
- **AND** the color SHALL be 65 or 71 (swamp green)
- **AND** the base movement cost SHALL be 2.5×
- **AND** the Japanese name SHALL be displayed as "沼"

### Requirement: Special terrain types
The system SHALL implement special Japanese cultural and natural landmarks.

#### Scenario: Hot spring (onsen) terrain
- **WHEN** the system generates geothermal areas (near mountains)
- **THEN** the terrain type SHALL be Onsen
- **AND** the symbol SHALL be ◎
- **AND** the color SHALL be 248 (stone) with steam effect
- **AND** the base movement cost SHALL be 1.0×
- **AND** resting SHALL regenerate 20 stamina (double normal)
- **AND** the Japanese name SHALL be displayed as "温泉"

#### Scenario: Torii gate terrain
- **WHEN** the system generates shrine entrances (forest/mountain locations)
- **THEN** the terrain type SHALL be Torii
- **AND** the symbol SHALL be ⛩
- **AND** the color SHALL be 196 (vermillion)
- **AND** the base movement cost SHALL be 1.0×
- **AND** the Japanese name SHALL be displayed as "鳥居"

#### Scenario: Bridge terrain
- **WHEN** the system generates crossings over rivers
- **THEN** the terrain type SHALL be Bridge
- **AND** the symbol SHALL be =
- **AND** the color SHALL be 172-178 (wood) or 94 (stone)
- **AND** the base movement cost SHALL be 1.0×
- **AND** the Japanese name SHALL be displayed as "橋"

### Requirement: Terrain type registry
The system SHALL maintain a registry of all terrain types with their properties.

#### Scenario: Registry lookup
- **WHEN** the system needs terrain properties
- **THEN** it SHALL query the terrain registry by terrain type ID
- **AND** receive: symbol, color, movement cost, Japanese name, passability
