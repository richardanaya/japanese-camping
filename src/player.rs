pub const MAX_STAMINA: i32 = 100;
pub const REST_REGEN: i32 = 10;
pub const ONSEN_REGEN: i32 = 20;

#[derive(Debug, Clone)]
pub struct Player {
    pub x: usize,
    pub y: usize,
    pub stamina: i32,
    pub turn: u32,
}

impl Player {
    pub fn new(x: usize, y: usize) -> Self {
        Player {
            x,
            y,
            stamina: MAX_STAMINA,
            turn: 0,
        }
    }

    pub fn rest(&mut self, is_onsen: bool) -> i32 {
        let regen = if is_onsen { ONSEN_REGEN } else { REST_REGEN };
        let old_stamina = self.stamina;
        self.stamina = (self.stamina + regen).min(MAX_STAMINA);
        self.turn += 1;
        self.stamina - old_stamina
    }

    pub fn consume_stamina(&mut self, amount: i32) {
        self.stamina = (self.stamina - amount).max(0);
    }

    pub fn can_move(&self, cost: i32) -> bool {
        self.stamina >= cost
    }

    #[allow(dead_code)]
    pub fn position(&self) -> (usize, usize) {
        (self.x, self.y)
    }

    pub fn move_to(&mut self, x: usize, y: usize) {
        self.x = x;
        self.y = y;
        self.turn += 1;
    }
}
