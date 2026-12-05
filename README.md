# Street Ledger

A terminal "buy low, sell high" crime-trading game in Rust + [ratatui], in the
tradition of the 80s/90s DOS trading games. See [DESIGN.md](DESIGN.md) for the
research notes and full spec.

## Run

```bash
cargo run --release
```

Optional: `--seed N` for a reproducible game.

## Keys

| Key | Action |
|-----|--------|
| ↑/↓, j/k | select commodity |
| b / s | buy / sell (Enter with no number = max) |
| t | travel (1 day + fare) |
| r | rest: lay low here for a day (no fare, half the cop risk) |
| d / w | deposit to / withdraw from this city's stash |
| p | ship carried goods to another city's stash by courier |
| m | bank |
| l | loan shark (home city only) |
| g | gear shop & doctor |
| f / r / s | fight / run / surrender when the cops show up |
| ? | help |
| q | quit or retire |

High scores: `~/.local/share/street-ledger/scores.tsv`.

[ratatui]: https://ratatui.rs
