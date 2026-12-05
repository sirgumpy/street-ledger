mod game;
mod rng;
mod scores;
mod ui;

use game::{Game, LogKind, CITIES, DRUGS, HOME, N_CITIES, N_DRUGS, WEAPONS};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QtyAction {
    Buy(usize),
    Sell(usize),
    Stash(usize),
    Unstash(usize),
    Ship(usize, usize),
    BankDeposit,
    BankWithdraw,
    Borrow,
    Repay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityPurpose {
    Travel,
    Ship(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Qty { action: QtyAction, input: String, max: i64 },
    PickCity { purpose: CityPurpose, sel: usize },
    Bank,
    Shark,
    Shop { sel: usize },
    Help,
    ConfirmQuit,
}

pub const SHOP_ITEMS: usize = WEAPONS.len() - 1 + 3; // guns, vest, coat, doctor

pub struct App {
    pub game: Game,
    pub mode: Mode,
    pub sel: usize,
    pub quit: bool,
    pub final_scores: Option<(Vec<scores::Score>, Option<usize>)>,
    seed: Option<u64>,
}

impl App {
    fn new(seed: Option<u64>) -> Self {
        App { game: Game::new(seed), mode: Mode::Normal, sel: 0, quit: false, final_scores: None, seed }
    }

    fn report(&mut self, r: game::Res) {
        if let Err(e) = r {
            self.game.say(LogKind::Bad, e);
        }
    }

    fn qty(&mut self, action: QtyAction, max: i64) {
        if max <= 0 {
            let msg = match action {
                QtyAction::Buy(d) if self.game.prices[d].is_none() => "Nobody sells that here today.",
                QtyAction::Buy(_) => "You can't afford any, or your coat is full.",
                QtyAction::Sell(_) | QtyAction::Stash(_) | QtyAction::Ship(..) => "You aren't carrying any (or can't pay the courier).",
                QtyAction::Unstash(_) => "Nothing of that in this city's stash (or your coat is full).",
                QtyAction::Borrow => "The shark won't lend you any more.",
                _ => "Not possible right now.",
            };
            self.game.say(LogKind::Bad, msg);
            return;
        }
        self.mode = Mode::Qty { action, input: String::new(), max };
    }

    fn apply_qty(&mut self, action: QtyAction, n: i64) {
        let g = &mut self.game;
        let q = n.clamp(0, u32::MAX as i64) as u32;
        let r = match action {
            QtyAction::Buy(d) => g.buy(d, q),
            QtyAction::Sell(d) => g.sell(d, q),
            QtyAction::Stash(d) => g.deposit(d, q),
            QtyAction::Unstash(d) => g.withdraw(d, q),
            QtyAction::Ship(d, dest) => g.ship(d, q, dest),
            QtyAction::BankDeposit => g.bank_deposit(n),
            QtyAction::BankWithdraw => g.bank_withdraw(n),
            QtyAction::Borrow => g.borrow(n),
            QtyAction::Repay => g.repay(n),
        };
        self.report(r);
    }

    fn shop_buy(&mut self, sel: usize) {
        let n_guns = WEAPONS.len() - 1;
        let r = if sel < n_guns {
            self.game.buy_weapon(sel + 1)
        } else if sel == n_guns {
            self.game.buy_armor()
        } else if sel == n_guns + 1 {
            self.game.buy_coat()
        } else {
            self.game.heal()
        };
        self.report(r);
    }

    fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        if self.game.is_over() {
            match key.code {
                KeyCode::Char('n') => *self = App::new(self.seed.map(|s| s.wrapping_add(1))),
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                _ => {}
            }
            return;
        }
        if self.game.encounter.is_some() {
            let r = match key.code {
                KeyCode::Char('f') => self.game.fight(),
                KeyCode::Char('r') => self.game.run(),
                KeyCode::Char('s') => self.game.surrender(),
                _ => Ok(()),
            };
            self.report(r);
            self.mode = Mode::Normal;
            return;
        }

        let mode = std::mem::replace(&mut self.mode, Mode::Normal);
        match mode {
            Mode::Normal => self.on_normal(key.code),
            Mode::Qty { action, mut input, max } => match key.code {
                KeyCode::Esc => {}
                KeyCode::Enter => {
                    let n = if input.is_empty() { max } else { input.parse().unwrap_or(0) };
                    self.apply_qty(action, n);
                }
                KeyCode::Backspace => {
                    input.pop();
                    self.mode = Mode::Qty { action, input, max };
                }
                KeyCode::Char(c) if c.is_ascii_digit() && input.len() < 12 => {
                    input.push(c);
                    self.mode = Mode::Qty { action, input, max };
                }
                _ => self.mode = Mode::Qty { action, input, max },
            },
            Mode::PickCity { purpose, mut sel } => match key.code {
                KeyCode::Esc => {}
                KeyCode::Up | KeyCode::Char('k') => {
                    sel = (sel + N_CITIES - 1) % N_CITIES;
                    self.mode = Mode::PickCity { purpose, sel };
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    sel = (sel + 1) % N_CITIES;
                    self.mode = Mode::PickCity { purpose, sel };
                }
                KeyCode::Char(c @ '1'..='9') if (c as usize - '1' as usize) < N_CITIES => {
                    self.pick_city(purpose, c as usize - '1' as usize);
                }
                KeyCode::Enter => self.pick_city(purpose, sel),
                _ => self.mode = Mode::PickCity { purpose, sel },
            },
            Mode::Bank => match key.code {
                KeyCode::Char('d') => self.qty(QtyAction::BankDeposit, self.game.cash),
                KeyCode::Char('w') => self.qty(QtyAction::BankWithdraw, self.game.bank),
                KeyCode::Esc | KeyCode::Char('q') => {}
                _ => self.mode = Mode::Bank,
            },
            Mode::Shark => match key.code {
                KeyCode::Char('b') => self.qty(QtyAction::Borrow, self.game.max_borrow()),
                KeyCode::Char('r') => {
                    let max = self.game.cash.min(self.game.debt);
                    self.qty(QtyAction::Repay, max)
                }
                KeyCode::Esc | KeyCode::Char('q') => {}
                _ => self.mode = Mode::Shark,
            },
            Mode::Shop { mut sel } => {
                match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => return,
                    KeyCode::Up | KeyCode::Char('k') => sel = (sel + SHOP_ITEMS - 1) % SHOP_ITEMS,
                    KeyCode::Down | KeyCode::Char('j') => sel = (sel + 1) % SHOP_ITEMS,
                    KeyCode::Enter => self.shop_buy(sel),
                    _ => {}
                }
                self.mode = Mode::Shop { sel };
            }
            Mode::Help => {}
            Mode::ConfirmQuit => match key.code {
                KeyCode::Char('y') => self.quit = true,
                KeyCode::Char('r') => self.game.retire(),
                _ => {}
            },
        }
    }

    fn pick_city(&mut self, purpose: CityPurpose, city: usize) {
        match purpose {
            CityPurpose::Travel => {
                let r = self.game.travel(city);
                self.report(r);
            }
            CityPurpose::Ship(d) => {
                if city == self.game.city {
                    self.game.say(LogKind::Bad, "Pick a different city.");
                    self.mode = Mode::PickCity { purpose, sel: city };
                } else {
                    self.qty(QtyAction::Ship(d, city), self.game.max_ship(d) as i64);
                }
            }
        }
    }

    fn on_normal(&mut self, code: KeyCode) {
        let d = self.sel;
        match code {
            KeyCode::Up | KeyCode::Char('k') => self.sel = (self.sel + N_DRUGS - 1) % N_DRUGS,
            KeyCode::Down | KeyCode::Char('j') => self.sel = (self.sel + 1) % N_DRUGS,
            KeyCode::Char('b') => self.qty(QtyAction::Buy(d), self.game.max_buy(d) as i64),
            KeyCode::Char('s') => {
                let max = if self.game.prices[d].is_some() { self.game.inventory[d] } else { 0 };
                if self.game.prices[d].is_none() {
                    self.game.say(LogKind::Bad, format!("Nobody buys {} here today.", DRUGS[d].name));
                } else {
                    self.qty(QtyAction::Sell(d), max as i64)
                }
            }
            KeyCode::Char('d') => self.qty(QtyAction::Stash(d), self.game.inventory[d] as i64),
            KeyCode::Char('w') => self.qty(QtyAction::Unstash(d), self.game.max_withdraw(d) as i64),
            KeyCode::Char('t') => {
                self.mode = Mode::PickCity { purpose: CityPurpose::Travel, sel: (self.game.city + 1) % N_CITIES }
            }
            KeyCode::Char('r') => {
                let r = self.game.wait();
                self.report(r);
            }
            KeyCode::Char('p') => {
                if self.game.inventory[d] == 0 {
                    self.game.say(LogKind::Bad, format!("You aren't carrying any {}.", DRUGS[d].name));
                } else {
                    self.mode = Mode::PickCity {
                        purpose: CityPurpose::Ship(d),
                        sel: (self.game.city + 1) % N_CITIES,
                    }
                }
            }
            KeyCode::Char('m') => self.mode = Mode::Bank,
            KeyCode::Char('l') => {
                if self.game.city == HOME {
                    self.mode = Mode::Shark
                } else {
                    self.game.say(LogKind::Bad, format!("The loan shark only works out of {}.", CITIES[HOME]));
                }
            }
            KeyCode::Char('g') => self.mode = Mode::Shop { sel: 0 },
            KeyCode::Char('?') | KeyCode::Char('h') => self.mode = Mode::Help,
            KeyCode::Char('q') | KeyCode::Esc => self.mode = Mode::ConfirmQuit,
            _ => {}
        }
    }

    fn check_game_over(&mut self) {
        if self.game.is_over() && self.final_scores.is_none() {
            let score = self.game.net_worth();
            let rank = if self.game.ended == Some(game::EndReason::Dead) {
                "Dead".to_string()
            } else {
                game::rank_for(score).to_string()
            };
            self.final_scores = Some(scores::record(scores::Score { score, rank }));
        }
    }
}

fn parse_seed() -> Option<u64> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" => return args.next().and_then(|s| s.parse().ok()),
            "-h" | "--help" => {
                println!("street-ledger [--seed N]\n\nA terminal trading game. Press ? in game for help.");
                std::process::exit(0);
            }
            _ => {}
        }
    }
    None
}

fn main() -> std::io::Result<()> {
    let seed = parse_seed();
    let mut terminal = ratatui::init();
    let mut app = App::new(seed);
    let result = (|| -> std::io::Result<()> {
        while !app.quit {
            terminal.draw(|f| ui::draw(f, &app))?;
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press {
                    app.on_key(key);
                    app.check_game_over();
                }
        }
        Ok(())
    })();
    ratatui::restore();
    result
}
