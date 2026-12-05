//! Pure game rules. No terminal code here, so everything is unit-testable.

use crate::rng::Rng;

pub struct DrugSpec {
    pub name: &'static str,
    pub min: i64,
    pub max: i64,
}

pub const DRUGS: [DrugSpec; 8] = [
    DrugSpec { name: "Ecstasy", min: 10, max: 60 },
    DrugSpec { name: "Speed", min: 70, max: 250 },
    DrugSpec { name: "Weed", min: 300, max: 900 },
    DrugSpec { name: "Hash", min: 450, max: 1_300 },
    DrugSpec { name: "Shrooms", min: 600, max: 1_400 },
    DrugSpec { name: "Acid", min: 1_000, max: 4_500 },
    DrugSpec { name: "Heroin", min: 5_000, max: 14_000 },
    DrugSpec { name: "Cocaine", min: 15_000, max: 30_000 },
];
pub const N_DRUGS: usize = DRUGS.len();

/// Fictional cities. The first one is home: the only place with a loan shark.
pub const CITIES: [&str; 6] = [
    "Port Halcyon",
    "Ironvale",
    "Marisol Bay",
    "Cinder Heights",
    "Northgate",
    "Delta Row",
];
pub const N_CITIES: usize = CITIES.len();
pub const HOME: usize = 0;

pub struct WeaponSpec {
    pub name: &'static str,
    pub price: i64,
    pub dmg: (i64, i64),
    pub accuracy: i64,
}

pub const WEAPONS: [WeaponSpec; 4] = [
    WeaponSpec { name: "Bare fists", price: 0, dmg: (0, 0), accuracy: 0 },
    WeaponSpec { name: "Pocket pistol", price: 2_500, dmg: (6, 12), accuracy: 55 },
    WeaponSpec { name: "Pump shotgun", price: 6_000, dmg: (12, 24), accuracy: 50 },
    WeaponSpec { name: "SMG", price: 14_000, dmg: (10, 18), accuracy: 80 },
];

pub const START_CASH: i64 = 3_000;
pub const START_DEBT: i64 = 5_000;
pub const START_CAPACITY: u32 = 100;
pub const MAX_DAYS: u32 = 30;
pub const DEBT_INTEREST_PCT: i64 = 8;
pub const BANK_INTEREST_PCT: i64 = 2;
pub const MAX_DEBT: i64 = 40_000;
pub const FARE: i64 = 100;
pub const SHIP_COST_PER_UNIT: i64 = 25;
pub const SHIP_LOSS_PCT: i64 = 7;
pub const ARMOR_PRICE: i64 = 4_000;
pub const COAT_STEP: u32 = 40;
pub const COP_HP: i64 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogKind {
    Info,
    Good,
    Bad,
    Event,
}

#[derive(Debug, Clone)]
pub struct Shipment {
    pub drug: usize,
    pub qty: u32,
    pub dest: usize,
    pub arrives: u32,
}

#[derive(Debug, Clone)]
pub struct Encounter {
    /// Remaining hit points of each cop still chasing.
    pub cops: Vec<i64>,
    pub downed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    TimeUp,
    Dead,
    Retired,
}

pub struct Game {
    pub rng: Rng,
    pub day: u32,
    pub max_days: u32,
    pub city: usize,
    pub cash: i64,
    pub bank: i64,
    pub debt: i64,
    pub health: i64,
    pub capacity: u32,
    pub coat_level: u32,
    pub weapon: usize,
    pub armor: bool,
    pub inventory: [u32; N_DRUGS],
    pub vaults: [[u32; N_DRUGS]; N_CITIES],
    pub prices: [Option<i64>; N_DRUGS],
    pub shipments: Vec<Shipment>,
    pub encounter: Option<Encounter>,
    pub ended: Option<EndReason>,
    pub log: Vec<(LogKind, String)>,
}

pub type Res = Result<(), String>;

pub fn money(v: i64) -> String {
    let neg = v < 0;
    let s = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{}${}", if neg { "-" } else { "" }, out)
}

/// Rank thresholds by final net worth.
pub const RANKS: [(i64, &str); 7] = [
    (i64::MIN, "Broke & Hunted"),
    (0, "Street Runner"),
    (10_000, "Corner Hustler"),
    (50_000, "Dealer"),
    (250_000, "Supplier"),
    (1_000_000, "Boss"),
    (5_000_000, "Kingpin"),
];

pub fn rank_for(score: i64) -> &'static str {
    RANKS.iter().rev().find(|(t, _)| score >= *t).map(|r| r.1).unwrap()
}

impl Game {
    pub fn new(seed: Option<u64>) -> Self {
        let rng = seed.map(Rng::new).unwrap_or_else(Rng::from_time);
        let mut g = Game {
            rng,
            day: 1,
            max_days: MAX_DAYS,
            city: HOME,
            cash: START_CASH,
            bank: 0,
            debt: START_DEBT,
            health: 100,
            capacity: START_CAPACITY,
            coat_level: 0,
            weapon: 0,
            armor: false,
            inventory: [0; N_DRUGS],
            vaults: [[0; N_DRUGS]; N_CITIES],
            prices: [None; N_DRUGS],
            shipments: Vec::new(),
            encounter: None,
            ended: None,
            log: Vec::new(),
        };
        g.roll_prices();
        g.say(LogKind::Info, format!(
            "Day 1. You owe the loan shark in {} {}. You have {} days to get rich.",
            CITIES[HOME], money(START_DEBT), MAX_DAYS
        ));
        g
    }

    pub fn say(&mut self, kind: LogKind, msg: impl Into<String>) {
        self.log.push((kind, msg.into()));
        if self.log.len() > 500 {
            self.log.drain(..100);
        }
    }

    pub fn carried(&self) -> u32 {
        self.inventory.iter().sum()
    }

    pub fn free_space(&self) -> u32 {
        self.capacity.saturating_sub(self.carried())
    }

    pub fn net_worth(&self) -> i64 {
        self.cash + self.bank - self.debt
    }

    pub fn is_over(&self) -> bool {
        self.ended.is_some()
    }

    fn ensure_free(&self) -> Res {
        if self.is_over() {
            return Err("The game is over.".into());
        }
        if self.encounter.is_some() {
            return Err("Deal with the cops first!".into());
        }
        Ok(())
    }

    // ---------------------------------------------------------------- market

    pub fn max_buy(&self, d: usize) -> u32 {
        match self.prices[d] {
            Some(p) if p > 0 => ((self.cash / p) as u32).min(self.free_space()),
            _ => 0,
        }
    }

    pub fn buy(&mut self, d: usize, qty: u32) -> Res {
        self.ensure_free()?;
        let price = self.prices[d].ok_or("Nobody is selling that here today.")?;
        if qty == 0 {
            return Err("Nothing bought.".into());
        }
        if qty > self.free_space() {
            return Err(format!("Your coat only has room for {} more.", self.free_space()));
        }
        let cost = price * qty as i64;
        if cost > self.cash {
            return Err(format!("That costs {}, you have {}.", money(cost), money(self.cash)));
        }
        self.cash -= cost;
        self.inventory[d] += qty;
        self.say(LogKind::Info, format!("Bought {qty} {} for {}.", DRUGS[d].name, money(cost)));
        Ok(())
    }

    pub fn sell(&mut self, d: usize, qty: u32) -> Res {
        self.ensure_free()?;
        let price = self.prices[d].ok_or("Nobody is buying that here today.")?;
        if qty == 0 || qty > self.inventory[d] {
            return Err(format!("You carry {} {}.", self.inventory[d], DRUGS[d].name));
        }
        let gain = price * qty as i64;
        self.cash += gain;
        self.inventory[d] -= qty;
        self.say(LogKind::Good, format!("Sold {qty} {} for {}.", DRUGS[d].name, money(gain)));
        Ok(())
    }

    // ------------------------------------------------------------ city stash

    pub fn deposit(&mut self, d: usize, qty: u32) -> Res {
        self.ensure_free()?;
        if qty == 0 || qty > self.inventory[d] {
            return Err(format!("You carry {} {}.", self.inventory[d], DRUGS[d].name));
        }
        self.inventory[d] -= qty;
        self.vaults[self.city][d] += qty;
        self.say(LogKind::Info, format!("Stashed {qty} {} in the {} stash.", DRUGS[d].name, CITIES[self.city]));
        Ok(())
    }

    pub fn max_withdraw(&self, d: usize) -> u32 {
        self.vaults[self.city][d].min(self.free_space())
    }

    pub fn withdraw(&mut self, d: usize, qty: u32) -> Res {
        self.ensure_free()?;
        let have = self.vaults[self.city][d];
        if qty == 0 || qty > have {
            return Err(format!("The stash here holds {have} {}.", DRUGS[d].name));
        }
        if qty > self.free_space() {
            return Err(format!("Your coat only has room for {} more.", self.free_space()));
        }
        self.vaults[self.city][d] -= qty;
        self.inventory[d] += qty;
        self.say(LogKind::Info, format!("Took {qty} {} from the stash.", DRUGS[d].name));
        Ok(())
    }

    // -------------------------------------------------------------- shipping

    pub fn max_ship(&self, d: usize) -> u32 {
        (self.inventory[d] as i64).min(self.cash / SHIP_COST_PER_UNIT).max(0) as u32
    }

    pub fn ship(&mut self, d: usize, qty: u32, dest: usize) -> Res {
        self.ensure_free()?;
        if dest == self.city {
            return Err("Just put it in the stash, you're already here.".into());
        }
        if qty == 0 || qty > self.inventory[d] {
            return Err(format!("You carry {} {}.", self.inventory[d], DRUGS[d].name));
        }
        let cost = SHIP_COST_PER_UNIT * qty as i64;
        if cost > self.cash {
            return Err(format!("The courier wants {}.", money(cost)));
        }
        let days = self.rng.range(1, 3) as u32;
        self.cash -= cost;
        self.inventory[d] -= qty;
        self.shipments.push(Shipment { drug: d, qty, dest, arrives: self.day + days });
        self.say(LogKind::Info, format!(
            "Courier takes {qty} {} to {} for {} (ETA {days} day{}).",
            DRUGS[d].name, CITIES[dest], money(cost), if days == 1 { "" } else { "s" }
        ));
        Ok(())
    }

    // ------------------------------------------------------- bank and shark

    pub fn bank_deposit(&mut self, amt: i64) -> Res {
        self.ensure_free()?;
        if amt <= 0 || amt > self.cash {
            return Err("You don't have that much cash.".into());
        }
        self.cash -= amt;
        self.bank += amt;
        self.say(LogKind::Info, format!("Deposited {}.", money(amt)));
        Ok(())
    }

    pub fn bank_withdraw(&mut self, amt: i64) -> Res {
        self.ensure_free()?;
        if amt <= 0 || amt > self.bank {
            return Err("You don't have that much in the bank.".into());
        }
        self.bank -= amt;
        self.cash += amt;
        self.say(LogKind::Info, format!("Withdrew {}.", money(amt)));
        Ok(())
    }

    pub fn max_borrow(&self) -> i64 {
        (MAX_DEBT - self.debt).max(0)
    }

    pub fn borrow(&mut self, amt: i64) -> Res {
        self.ensure_free()?;
        if self.city != HOME {
            return Err(format!("The loan shark only does business in {}.", CITIES[HOME]));
        }
        if amt <= 0 || amt > self.max_borrow() {
            return Err(format!("The shark will lend you at most {}.", money(self.max_borrow())));
        }
        self.debt += amt;
        self.cash += amt;
        self.say(LogKind::Bad, format!("Borrowed {} at {DEBT_INTEREST_PCT}% a day.", money(amt)));
        Ok(())
    }

    pub fn repay(&mut self, amt: i64) -> Res {
        self.ensure_free()?;
        if self.city != HOME {
            return Err(format!("The loan shark only does business in {}.", CITIES[HOME]));
        }
        if amt <= 0 || amt > self.cash.min(self.debt) {
            return Err("Can't repay that amount.".into());
        }
        self.debt -= amt;
        self.cash -= amt;
        self.say(LogKind::Good, format!("Repaid {}. Debt now {}.", money(amt), money(self.debt)));
        Ok(())
    }

    // ------------------------------------------------------------------ shop

    pub fn coat_price(&self) -> i64 {
        2_000 * (self.coat_level as i64 + 1)
    }

    pub fn buy_weapon(&mut self, w: usize) -> Res {
        self.ensure_free()?;
        let spec = WEAPONS.get(w).ok_or("No such weapon.")?;
        if w <= self.weapon {
            return Err("You already have something at least that good.".into());
        }
        if spec.price > self.cash {
            return Err(format!("{} costs {}.", spec.name, money(spec.price)));
        }
        self.cash -= spec.price;
        self.weapon = w;
        self.say(LogKind::Good, format!("You now pack a {}.", spec.name));
        Ok(())
    }

    pub fn buy_armor(&mut self) -> Res {
        self.ensure_free()?;
        if self.armor {
            return Err("You already wear a vest.".into());
        }
        if ARMOR_PRICE > self.cash {
            return Err(format!("A vest costs {}.", money(ARMOR_PRICE)));
        }
        self.cash -= ARMOR_PRICE;
        self.armor = true;
        self.say(LogKind::Good, "You strap on a bulletproof vest.");
        Ok(())
    }

    pub fn buy_coat(&mut self) -> Res {
        self.ensure_free()?;
        let p = self.coat_price();
        if p > self.cash {
            return Err(format!("A bigger coat costs {}.", money(p)));
        }
        self.cash -= p;
        self.coat_level += 1;
        self.capacity += COAT_STEP;
        self.say(LogKind::Good, format!("Bigger coat: you can now carry {}.", self.capacity));
        Ok(())
    }

    pub fn heal_price(&self) -> i64 {
        (100 - self.health).max(0) * 40
    }

    pub fn heal(&mut self) -> Res {
        self.ensure_free()?;
        let p = self.heal_price();
        if p == 0 {
            return Err("You're in perfect health.".into());
        }
        if p > self.cash {
            return Err(format!("The back-alley doctor wants {}.", money(p)));
        }
        self.cash -= p;
        self.health = 100;
        self.say(LogKind::Good, format!("Patched up for {}.", money(p)));
        Ok(())
    }

    // ---------------------------------------------------------------- travel

    pub fn travel(&mut self, dest: usize) -> Res {
        self.ensure_free()?;
        if dest == self.city {
            return Err("You're already here.".into());
        }
        if self.cash >= FARE {
            self.cash -= FARE;
        } else {
            self.say(LogKind::Info, "Too broke for a ticket, you hitch a ride.");
        }
        self.city = dest;
        self.next_day(false);
        Ok(())
    }

    /// Stay in the current city for a day: no fare, but time (and interest) still passes.
    /// Laying low halves the chance the cops notice you.
    pub fn wait(&mut self) -> Res {
        self.ensure_free()?;
        self.say(LogKind::Info, format!("You lay low in {} for a day.", CITIES[self.city]));
        self.next_day(true);
        Ok(())
    }

    /// End the game early (counts as a normal finish for scoring).
    pub fn retire(&mut self) {
        if self.ended.is_none() {
            self.ended = Some(EndReason::Retired);
            self.encounter = None;
        }
    }

    fn next_day(&mut self, stayed: bool) {
        self.day += 1;
        if self.debt > 0 {
            self.debt += (self.debt * DEBT_INTEREST_PCT + 99) / 100;
        }
        self.bank += self.bank * BANK_INTEREST_PCT / 100;
        self.deliver_shipments();
        if self.day > self.max_days {
            self.day = self.max_days;
            self.ended = Some(EndReason::TimeUp);
            self.say(LogKind::Event, "Time's up! Your career is over.");
            return;
        }
        if stayed {
            self.say(LogKind::Info, format!("Day {}: a new day in {}.", self.day, CITIES[self.city]));
        } else {
            self.say(LogKind::Info, format!("Day {}: you arrive in {}.", self.day, CITIES[self.city]));
        }
        if self.day == self.max_days {
            self.say(LogKind::Event, "Last day! Sell everything; goods are worthless at the end.");
        }
        self.roll_prices();
        self.roll_event();
        self.roll_cops(stayed);
    }

    fn deliver_shipments(&mut self) {
        let day = self.day;
        let (due, rest): (Vec<_>, Vec<_>) = self.shipments.drain(..).partition(|s| s.arrives <= day);
        self.shipments = rest;
        for s in due {
            if self.rng.chance(SHIP_LOSS_PCT) {
                self.say(LogKind::Bad, format!(
                    "Your courier to {} vanished with {} {}.", CITIES[s.dest], s.qty, DRUGS[s.drug].name
                ));
            } else {
                self.vaults[s.dest][s.drug] += s.qty;
                self.say(LogKind::Good, format!(
                    "Shipment of {} {} arrived in the {} stash.", s.qty, DRUGS[s.drug].name, CITIES[s.dest]
                ));
            }
        }
    }

    fn roll_prices(&mut self) {
        loop {
            for (d, spec) in DRUGS.iter().enumerate() {
                self.prices[d] = if self.rng.chance(78) {
                    Some(self.rng.range(spec.min, spec.max))
                } else {
                    None
                };
            }
            if self.prices.iter().filter(|p| p.is_some()).count() >= 3 {
                break;
            }
        }
    }

    fn random_available(&mut self) -> usize {
        let avail: Vec<usize> = (0..N_DRUGS).filter(|&d| self.prices[d].is_some()).collect();
        avail[self.rng.range(0, avail.len() as i64 - 1) as usize]
    }

    fn roll_event(&mut self) {
        let r = self.rng.range(0, 99);
        match r {
            0..=13 => {
                let d = self.random_available();
                let div = self.rng.range(2, 4);
                self.prices[d] = self.prices[d].map(|p| (p / div).max(1));
                self.say(LogKind::Event, format!(
                    "A big {} shipment flooded {}. Prices crash!", DRUGS[d].name, CITIES[self.city]
                ));
            }
            14..=27 => {
                let d = self.random_available();
                let mul = self.rng.range(2, 4);
                self.prices[d] = self.prices[d].map(|p| p * mul);
                self.say(LogKind::Event, format!(
                    "Police seized a {} stockpile. Buyers pay through the nose!", DRUGS[d].name
                ));
            }
            28..=32 => {
                let d = self.rng.range(0, 4) as usize;
                let qty = (self.rng.range(3, 12) as u32).min(self.free_space());
                if qty > 0 {
                    self.inventory[d] += qty;
                    self.say(LogKind::Good, format!("You find {qty} {} in an abandoned car!", DRUGS[d].name));
                }
            }
            33..=36 if self.cash > 0 => {
                let pct = self.rng.range(10, 30);
                let lost = self.cash * pct / 100;
                self.cash -= lost;
                self.say(LogKind::Bad, format!("You got mugged in a stairwell and lost {}.", money(lost)));
            }
            37..=40 if self.debt > 15_000 => {
                let dmg = self.rng.range(5, 15);
                self.hurt(dmg);
                self.say(LogKind::Bad, format!(
                    "The shark's goons remind you about your debt. (-{dmg} health)"
                ));
            }
            _ => {}
        }
    }

    fn roll_cops(&mut self, laying_low: bool) {
        if self.is_over() {
            return;
        }
        let load = self.carried() as i64 * 100 / self.capacity.max(1) as i64;
        let mut pct = 8 + load / 5;
        if laying_low {
            pct /= 2;
        }
        if self.carried() > 0 && self.rng.chance(pct) {
            let extra = self.rng.range(0, (self.day as i64 / 7).min(3));
            let n = 1 + extra as usize;
            self.encounter = Some(Encounter { cops: vec![COP_HP; n], downed: 0 });
            self.say(LogKind::Bad, format!(
                "{n} cop{} spotted you and {} chase!",
                if n == 1 { "" } else { "s" },
                if n == 1 { "gives" } else { "give" }
            ));
        }
    }

    // ---------------------------------------------------------------- combat

    fn hurt(&mut self, dmg: i64) {
        self.health -= dmg;
        if self.health <= 0 {
            self.health = 0;
            self.ended = Some(EndReason::Dead);
            self.encounter = None;
            self.say(LogKind::Bad, "You're dead. The streets claim another.");
        }
    }

    fn cops_fire(&mut self) {
        let n = self.encounter.as_ref().map(|e| e.cops.len()).unwrap_or(0);
        for _ in 0..n {
            if self.is_over() {
                return;
            }
            if self.rng.chance(30) {
                let mut dmg = self.rng.range(3, 9);
                if self.armor {
                    dmg = (dmg / 2).max(1);
                }
                self.say(LogKind::Bad, format!("A cop hits you for {dmg}."));
                self.hurt(dmg);
            }
        }
        if !self.is_over() && n > 0 {
            self.say(LogKind::Info, format!("Health: {}.", self.health));
        }
    }

    pub fn fight(&mut self) -> Res {
        if self.encounter.is_none() {
            return Err("Nobody to fight.".into());
        }
        if self.weapon == 0 {
            return Err("You have no gun. Run or surrender!".into());
        }
        let w = &WEAPONS[self.weapon];
        if self.rng.chance(w.accuracy) {
            let dmg = self.rng.range(w.dmg.0, w.dmg.1);
            let enc = self.encounter.as_mut().unwrap();
            enc.cops[0] -= dmg;
            if enc.cops[0] <= 0 {
                enc.cops.remove(0);
                enc.downed += 1;
                self.say(LogKind::Good, "You take down a cop!");
            } else {
                self.say(LogKind::Good, format!("You hit a cop for {dmg}."));
            }
        } else {
            self.say(LogKind::Info, "You miss.");
        }
        let enc = self.encounter.as_ref().unwrap();
        if enc.cops.is_empty() {
            let loot = self.rng.range(200, 900) * enc.downed as i64;
            self.cash += loot;
            self.encounter = None;
            self.say(LogKind::Good, format!("You got away clean, and picked up {} they dropped.", money(loot)));
            return Ok(());
        }
        self.cops_fire();
        Ok(())
    }

    pub fn run(&mut self) -> Res {
        let n = self.encounter.as_ref().ok_or("Nobody is chasing you.")?.cops.len() as i64;
        if self.rng.chance((55 - 8 * n).max(15)) {
            self.encounter = None;
            self.say(LogKind::Good, "You lose them in the back alleys.");
        } else {
            self.say(LogKind::Bad, "They're still on your tail!");
            self.cops_fire();
        }
        Ok(())
    }

    pub fn surrender(&mut self) -> Res {
        if self.encounter.is_none() {
            return Err("Nobody to surrender to.".into());
        }
        let fine = self.cash / 4;
        self.cash -= fine;
        self.inventory = [0; N_DRUGS];
        self.encounter = None;
        self.say(LogKind::Bad, format!(
            "You give up. They take everything you carry and fine you {}.", money(fine)
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet_game() -> Game {
        let mut g = Game::new(Some(42));
        g.prices = [Some(100); N_DRUGS];
        g
    }

    #[test]
    fn buy_and_sell_keep_books() {
        let mut g = quiet_game();
        g.buy(0, 10).unwrap();
        assert_eq!(g.cash, START_CASH - 1_000);
        assert_eq!(g.inventory[0], 10);
        g.prices[0] = Some(150);
        g.sell(0, 10).unwrap();
        assert_eq!(g.cash, START_CASH + 500);
        assert_eq!(g.inventory[0], 0);
    }

    #[test]
    fn cannot_overfill_coat_or_overspend() {
        let mut g = quiet_game();
        g.cash = 1_000_000;
        assert!(g.buy(0, START_CAPACITY + 1).is_err());
        assert_eq!(g.max_buy(0), START_CAPACITY);
        g.cash = 50;
        assert!(g.buy(0, 1).is_err());
        assert_eq!(g.max_buy(0), 0);
    }

    #[test]
    fn stash_roundtrip() {
        let mut g = quiet_game();
        g.buy(1, 5).unwrap();
        g.deposit(1, 5).unwrap();
        assert_eq!(g.vaults[HOME][1], 5);
        assert_eq!(g.carried(), 0);
        g.withdraw(1, 2).unwrap();
        assert_eq!(g.inventory[1], 2);
        assert_eq!(g.vaults[HOME][1], 3);
    }

    #[test]
    fn travel_advances_day_and_charges_interest() {
        let mut g = quiet_game();
        g.travel(1).unwrap();
        g.encounter = None;
        assert_eq!(g.day, 2);
        assert_eq!(g.city, 1);
        assert_eq!(g.debt, START_DEBT + START_DEBT * DEBT_INTEREST_PCT / 100);
    }

    #[test]
    fn waiting_passes_a_day_without_fare_or_moving() {
        let mut g = quiet_game();
        let cash = g.cash;
        g.wait().unwrap();
        assert_eq!(g.day, 2);
        assert_eq!(g.city, HOME);
        assert_eq!(g.debt, START_DEBT + START_DEBT * DEBT_INTEREST_PCT / 100);
        // No fare is charged; only a random mugging can change cash.
        if g.log.iter().any(|(_, m)| m.contains("mugged")) {
            assert!(g.cash < cash);
        } else {
            assert_eq!(g.cash, cash);
        }
    }

    #[test]
    fn shipments_arrive_or_vanish() {
        let mut g = quiet_game();
        g.buy(2, 10).unwrap();
        g.ship(2, 10, 3).unwrap();
        assert_eq!(g.shipments.len(), 1);
        for dest in [1, 2, 1, 2] {
            g.encounter = None;
            g.travel(dest).unwrap();
        }
        assert!(g.shipments.is_empty());
        let arrived = g.vaults[3][2];
        assert!(arrived == 10 || arrived == 0);
    }

    #[test]
    fn game_ends_after_max_days() {
        let mut g = quiet_game();
        for i in 0..MAX_DAYS {
            g.encounter = None;
            g.health = 100;
            if g.is_over() {
                break;
            }
            g.travel(if i % 2 == 0 { 1 } else { 2 }).unwrap();
        }
        assert_eq!(g.ended, Some(EndReason::TimeUp));
        assert!(g.travel(3).is_err());
    }

    #[test]
    fn shark_only_at_home() {
        let mut g = quiet_game();
        g.borrow(1_000).unwrap();
        assert_eq!(g.debt, START_DEBT + 1_000);
        g.city = 2;
        assert!(g.repay(1_000).is_err());
    }

    #[test]
    fn surrender_confiscates_goods() {
        let mut g = quiet_game();
        g.buy(0, 10).unwrap();
        g.encounter = Some(Encounter { cops: vec![COP_HP], downed: 0 });
        assert!(g.buy(0, 1).is_err());
        g.surrender().unwrap();
        assert_eq!(g.carried(), 0);
        assert!(g.encounter.is_none());
    }

    #[test]
    fn ranks_and_money_format() {
        assert_eq!(rank_for(-5), "Broke & Hunted");
        assert_eq!(rank_for(60_000), "Dealer");
        assert_eq!(rank_for(9_000_000), "Kingpin");
        assert_eq!(money(1_234_567), "$1,234,567");
        assert_eq!(money(-950), "-$950");
    }
}
