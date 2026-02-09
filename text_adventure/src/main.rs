struct Player {
    name: String,
    health: i32,
}

impl Player {
    fn new(name: &str) -> Player {
        Player {
            name: String::from(name),
            health: 100,
        }
    }

    fn stats(&self) {
        println!("Stats -> Name: {}, HP: {}", self.name, self.health);
    }

    fn take_damage(&mut self, amount: i32) {
        self.health -= amount;
        println!("{} took {} damage!", self.name, amount);
    }
}

fn main() {
    // 1. Create a player (Instantiate the Struct)
    let mut p1 = Player::new("Hero");

    // 2. Print the player stats
    p1.stats();
    

    // 3. Modify the player
    p1.take_damage(20);
    p1.stats();
}
