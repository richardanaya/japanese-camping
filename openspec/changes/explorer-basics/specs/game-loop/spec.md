## ADDED Requirements

### Requirement: Event-driven game loop
The system SHALL run an event-driven game loop using crossterm for input handling and screen updates.

#### Scenario: Game loop execution
- **WHEN** the game starts
- **THEN** the system SHALL initialize terminal in raw mode
- **AND** enter a loop that:
  - Reads input events
  - Updates game state
  - Renders the screen
  - Runs at approximately 60 FPS

#### Scenario: Graceful shutdown
- **WHEN** the player presses 'q' or Ctrl+C
- **THEN** the system SHALL restore terminal to normal mode
- **AND** exit cleanly without leaving terminal in raw mode

### Requirement: Turn-based movement system
The system SHALL process player movement as discrete turns.

#### Scenario: Turn processing
- **WHEN** the player presses a movement key (h/j/k/l)
- **THEN** the system SHALL:
  - Calculate movement cost
  - Update player position if valid
  - Consume stamina
  - Increment turn counter
  - Update display

#### Scenario: Resting turns
- **WHEN** the player presses 'r'
- **THEN** the system SHALL:
  - Consume one turn
  - Regenerate 10 stamina points
  - Display resting message

### Requirement: Keyboard input handling
The system SHALL handle keyboard input via crossterm events.

#### Scenario: Movement keys
- **WHEN** the player presses 'h'
- **THEN** the player SHALL move left

- **WHEN** the player presses 'j'
- **THEN** the player SHALL move down

- **WHEN** the player presses 'k'
- **THEN** the player SHALL move up

- **WHEN** the player presses 'l'
- **THEN** the player SHALL move right

#### Scenario: Other commands
- **WHEN** the player presses 'q'
- **THEN** the game SHALL quit

- **WHEN** the player presses 'r'
- **THEN** the player SHALL rest for one turn

- **WHEN** the player presses 'm'
- **THEN** the system SHALL toggle mini-map display (future feature)

### Requirement: Terminal resize handling
The system SHALL handle terminal resize events gracefully.

#### Scenario: Terminal resize
- **WHEN** the terminal window is resized
- **THEN** the system SHALL:
  - Detect the new terminal dimensions
  - Adjust viewport size accordingly
  - Re-render the entire screen
  - Maintain player centered if possible

### Requirement: Game state management
The system SHALL maintain game state including player, map, and turn counter.

#### Scenario: State components
- **WHEN** the game is running
- **THEN** the system SHALL maintain:
  - Player position (x, y coordinates)
  - Player stamina (0-100)
  - Current map data
  - Turn counter
  - Current message/log
  - Seed for reproducible worlds

#### Scenario: State updates
- **WHEN** the player moves successfully
- **THEN** the system SHALL update player position
- **AND** decrement stamina by movement cost
- **AND** increment turn counter
- **AND** update current location information
