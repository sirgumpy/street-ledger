# Street Ledger: research notes and design spec

## 1. Research: the Drug Lord lineage

### Family tree
| Year | Title | Platform | Notes |
|------|-------|----------|-------|
| 1984 | *Drug Wars* (John E. Dell) | DOS | Origin of the genre: buy and sell drugs across New York boroughs before a deadline, with a loan shark, a bank and police chases. |
| 1991 | *Druglord* (FantasyWare) | DOS, shareware (v2.0 shareware, v2.1 registered) | A reworked *Drug Wars*. Text UI. Reviewers called it "a surprisingly deep financial simulation." Saved high scores track cash in bank, remaining debt and weapon counts (AK-47, Uzi). |
| 2000 | *Drug Lord 2* (Fred Bulback) | Windows | Described as "an homage to the original Druglord, with basically the same objectives, though much enhanced game play." The whole interface was redone. |
| 2010s | *Drug Lord 2* (mobile) | Android | Port/remake. The free version is limited to 30 days, with ads to unlock more; ranks gate extra days. |

### What *Drug Lord 2* added (sourced)
- **Many cities, each with its own market** and its own daily prices.
- **Loan sharks** that lend money. They get angry if you don't pay.
- **A wide range of weapons** to fend off pursuers.
- **Global shipping**: send drugs from one city to another and pick them up later. Couriers can be unreliable.
- **A drug vault in every city**: store goods and come back for them later.
- **Six ranks** to climb.
- **Price graphs** (mobile version) that punish bad timing.
- **A time limit**, usually 30 days, with the score taken at the end.

### Genre conventions shared by the whole lineage
- A fixed number of days; travel uses up a day.
- Random daily prices inside a per-commodity range, plus news events that crash or spike a price.
- A carrying limit ("coat" or "trench coat") that you can upgrade.
- Debt with high daily compound interest; a bank with low interest.
- Random encounters: police chases (fight, run or surrender), muggings, found stashes.
- Score = net cash at the end. Goods you still hold count for nothing.

### Research gaps
The main reference pages (MobyGames, retro-replay, a fan page) could not be fetched from this environment, so the details above come from search-result summaries. These things were not confirmed: exact *Drug Lord 2* city and drug lists, starting money, interest rates, the names of the six ranks, and how its combat worked. Street Ledger's numbers are therefore original choices tuned for the genre. They are not copied values.

### Sources
- MobyGames, *Drug Lord 2*: https://www.mobygames.com/game/18468/drug-lord-2/
- MobyGames, *Drug Lord 2* reviews: https://www.mobygames.com/game/18468/drug-lord-2/reviews/windows/
- Wikipedia, *Drug Wars* (video game): https://en.wikipedia.org/wiki/Drug_Wars_(video_game)
- Fan page: https://nexus23.com/druglord/
- Retro Replay, *Drug Lord 2* / *Druglord*: https://retro-replay.com/db/windows/drug-lord-2 , https://retro-replay.com/db/dos/druglord
- HonestGamers, *Drug Lord* review: https://www.honestgamers.com/664/pc/drug-lord/review.html
- MyAbandonware, *Druglord*: https://www.myabandonware.com/game/druglord-1bd
- Google Play, *Drug Lord 2*: https://play.google.com/store/apps/details?id=com.cj.druglord2

## 2. Positioning
Street Ledger is an **original game in this genre**. It uses the same well-known mechanics (trading, debt, stashes, couriers, chases, ranks), but its name, cities, text, numbers and UI are its own. It is not a clone of any one title.

## 3. MVP spec (what is implemented)

### Core loop
1. Look at the market in your current city.
2. Buy, sell, stash, ship, bank, borrow, or buy gear.
3. Travel to another city. This costs one day and the $100 fare (you hitch a ride for free when broke).
   Or **rest** (lay low) to stay put for a day: no fare, and half the usual chance of the cops spotting you.
4. On arrival (or after resting): interest is charged, couriers deliver, new prices are rolled, a news event may fire, and the cops may spot you.
5. After day 30 (or when you retire or die) the game ends. Score = cash + bank − debt.

### Numbers
| Item | Value |
|------|-------|
| Length | 30 days |
| Starting cash / debt | $3,000 / $5,000 |
| Debt interest | 8% per day, compounding; max debt $40,000 |
| Bank interest | 2% per day; available in every city |
| Loan shark | Port Halcyon (home) only |
| Coat | 100 units; +40 per upgrade at $2,000 × level |
| Courier | $25/unit, 1–3 days, 7% chance it vanishes; delivers to the destination city's stash |
| Health | 100; back-alley doctor costs $40 per point |

### Commodities (usual price range)
Ecstasy $10–60 · Speed $70–250 · Weed $300–900 · Hash $450–1,300 · Shrooms $600–1,400 · Acid $1,000–4,500 · Heroin $5,000–14,000 · Cocaine $15,000–30,000.
Each one is on sale in a city on a given day with 78% probability (at least 3 per city).

### Cities (fictional)
Port Halcyon (home), Ironvale, Marisol Bay, Cinder Heights, Northgate, Delta Row.

### Daily events (at most one per arrival)
- 14%: glut. One commodity's price drops to ½–¼.
- 14%: seizure. One commodity's price rises ×2–×4.
- 5%: you find 3–12 units of a cheap commodity.
- 4%: mugged; you lose 10–30% of your cash.
- 4%, only if debt is over $15k: the shark's goons beat you up (−5 to −15 health).

### Police
- Chance per arrival (only when carrying goods): 8% + (coat fill % ÷ 5), halved when resting.
- Size: 1 + rand(0..=min(day/7, 3)) cops, 20 HP each.
- **Fight** (needs a gun): your shot rolls the weapon's accuracy and damage. Each surviving cop then gets a 30% chance to hit for 3–9 (a vest halves it). Clearing all cops gives you $200–900 per downed cop.
- **Run**: success chance is 55% − 8% × cops (minimum 15%). On failure the cops fire.
- **Surrender**: they take everything you carry and a 25% cash fine.
- Health reaching 0 ends the game.

### Gear
Pocket pistol $2.5k (6–12 dmg, 55%) · Pump shotgun $6k (12–24, 50%) · SMG $14k (10–18, 80%) · Kevlar vest $4k · Bigger coat · Doctor.

### Ranks (final net worth)
<0 Broke & Hunted · 0 Street Runner · 10k Corner Hustler · 50k Dealer · 250k Supplier · 1M Boss · 5M Kingpin. A death is recorded as "Dead".

### High scores
Top 10, saved in `$XDG_DATA_HOME/street-ledger/scores.tsv` (default `~/.local/share/...`).

## 4. Architecture
- `src/game.rs`: pure rules and state. No I/O. Unit-tested.
- `src/rng.rs`: seedable xorshift64* (`--seed N` gives reproducible runs).
- `src/scores.rs`: the high-score file.
- `src/ui.rs`: ratatui rendering: header, market table, empire panel, news log, modal popups.
- `src/main.rs`: app state machine (`Mode`), key handling and the event loop.

## 5. Out of scope for the MVP (next steps)
- Save/load of a game in progress.
- Price history sparklines per commodity (ratatui `Sparkline`).
- Distances between cities (variable travel time and fares) and city-specific price biases.
- Henchmen/runners who carry extra capacity; reputation/heat per city.
- Shipping from the stash (not only from the coat); insured couriers.
- Difficulty settings and configurable game length.
- Mouse support and a resize-aware compact layout for terminals under 80 columns.
