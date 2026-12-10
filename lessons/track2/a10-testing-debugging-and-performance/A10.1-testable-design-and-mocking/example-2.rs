trait Dice {
    fn roll(&mut self) -> u32;
}

struct Lcg(u64);                                  // a tiny seeded generator, stand-in for rand's StdRng
impl Dice for Lcg {
    fn roll(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32 % 6 + 1
    }
}

struct Scripted(Vec<u32>);                        // a fake: returns exactly these values
impl Dice for Scripted {
    fn roll(&mut self) -> u32 { self.0.remove(0) }
}

fn play(dice: &mut impl Dice, turns: usize) -> (u32, bool) {
    let rolls: Vec<u32> = (0..turns).map(|_| dice.roll()).collect();
    let jackpot = rolls.windows(2).any(|w| w[0] == 6 && w[1] == 6);
    (rolls.iter().sum(), jackpot)
}

fn main() {
    let a = play(&mut Lcg(42), 10);
    let b = play(&mut Lcg(42), 10);
    println!("same seed, same game: {} ({a:?})", a == b);
    println!("scripted double six: {:?}", play(&mut Scripted(vec![2, 6, 6, 1]), 4));
    println!("scripted no jackpot: {:?}", play(&mut Scripted(vec![6, 1, 6, 1]), 4));
}