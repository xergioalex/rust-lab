struct Player {
    name: String,
    score: u32,
}

impl Player {
    fn name(&self) -> &str {
        &self.name
    }
}

fn main() {
    let mut player = Player { name: "Ana".into(), score: 0 };
    let name = player.name();
    player.score += 10;
    println!("{name} has {} points", player.score);
}
