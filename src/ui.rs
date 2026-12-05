use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Cell, Clear, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap},
};

use crate::game::{self, CITIES, DRUGS, HOME, LogKind, WEAPONS, money};
use crate::{App, CityPurpose, Mode, QtyAction};

const ACCENT: Color = Color::Yellow;

pub fn draw(f: &mut Frame, app: &App) {
    let [header, body, log, footer] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Min(10),
        Constraint::Length(9),
        Constraint::Length(1),
    ])
    .areas(f.area());
    let [market, side] = Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(body);

    draw_header(f, app, header);
    draw_market(f, app, market);
    draw_side(f, app, side);
    draw_log(f, app, log);
    draw_footer(f, app, footer);

    if app.game.is_over() {
        draw_game_over(f, app);
    } else if app.game.encounter.is_some() {
        draw_encounter(f, app);
    } else {
        draw_modal(f, app);
    }
}

fn kv(k: &str, v: String, color: Color) -> Vec<Span<'static>> {
    vec![Span::raw(format!("{k} ")).dark_gray(), Span::styled(v, Style::new().fg(color).bold()), Span::raw("   ")]
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let g = &app.game;
    let day_color = if g.day == g.max_days { Color::Red } else { Color::White };
    let health_color = match g.health {
        0..=30 => Color::Red,
        31..=60 => Color::Yellow,
        _ => Color::Green,
    };
    let mut l1 = Vec::new();
    l1.extend(kv("Day", format!("{}/{}", g.day, g.max_days), day_color));
    l1.extend(kv("City", CITIES[g.city].to_string(), Color::Cyan));
    l1.extend(kv("Health", g.health.to_string(), health_color));
    l1.extend(kv("Coat", format!("{}/{}", g.carried(), g.capacity), Color::White));
    l1.extend(kv("Gun", WEAPONS[g.weapon].name.to_string(), Color::White));
    if g.armor {
        l1.extend(kv("Vest", "yes".into(), Color::White));
    }
    let mut l2 = Vec::new();
    l2.extend(kv("Cash", money(g.cash), Color::Green));
    l2.extend(kv("Bank", money(g.bank), Color::Green));
    l2.extend(kv("Debt", money(g.debt), if g.debt > 0 { Color::Red } else { Color::Green }));
    l2.extend(kv("Net worth", money(g.net_worth()), Color::White));
    let p = Paragraph::new(vec![Line::from(l1), Line::from(l2)])
        .block(Block::bordered().title(" STREET LEDGER ".bold().fg(ACCENT)));
    f.render_widget(p, area);
}

fn draw_market(f: &mut Frame, app: &App, area: Rect) {
    let g = &app.game;
    let rows = DRUGS.iter().enumerate().map(|(d, spec)| {
        let (price, pstyle) = match g.prices[d] {
            Some(p) if p < spec.min => (money(p), Style::new().fg(Color::Green).bold()),
            Some(p) if p > spec.max => (money(p), Style::new().fg(Color::Red).bold()),
            Some(p) => (money(p), Style::new()),
            None => ("—".to_string(), Style::new().dark_gray()),
        };
        let dim = |n: u32| if n == 0 { Cell::from("·").dark_gray() } else { Cell::from(n.to_string()) };
        Row::new(vec![
            Cell::from(spec.name),
            Cell::from(Line::from(price).right_aligned()).style(pstyle),
            dim(g.inventory[d]),
            dim(g.vaults[g.city][d]),
            Cell::from(format!("{}–{}", money(spec.min), money(spec.max))).dark_gray(),
        ])
    });
    let table = Table::new(
        rows,
        [
            Constraint::Length(9),
            Constraint::Length(10),
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Min(10),
        ],
    )
    .header(Row::new(["Drug", "     Price", "Carry", "Stash", "Usual range"]).style(Style::new().fg(ACCENT).bold()))
    .column_spacing(2)
    .row_highlight_style(Style::new().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
    .highlight_symbol("▶ ")
    .block(Block::bordered().title(format!(" Market: {} ", CITIES[g.city])));
    let mut state = TableState::default().with_selected(Some(app.sel));
    f.render_stateful_widget(table, area, &mut state);
}

fn draw_side(f: &mut Frame, app: &App, area: Rect) {
    let g = &app.game;
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from("Stashes elsewhere".fg(ACCENT).bold()));
    let mut any = false;
    for (c, vault) in g.vaults.iter().enumerate() {
        if c == g.city {
            continue;
        }
        let items: Vec<String> =
            vault.iter().enumerate().filter(|(_, n)| **n > 0).map(|(d, n)| format!("{n} {}", DRUGS[d].name)).collect();
        if !items.is_empty() {
            any = true;
            lines.push(Line::from(vec![
                Span::raw(format!(" {}: ", CITIES[c])).cyan(),
                Span::raw(items.join(", ")),
            ]));
        }
    }
    if !any {
        lines.push(Line::from(" (none)").dark_gray());
    }
    lines.push(Line::raw(""));
    lines.push(Line::from("Couriers in transit".fg(ACCENT).bold()));
    if g.shipments.is_empty() {
        lines.push(Line::from(" (none)").dark_gray());
    }
    for s in &g.shipments {
        lines.push(Line::raw(format!(
            " {} {} → {} (day {})",
            s.qty, DRUGS[s.drug].name, CITIES[s.dest], s.arrives
        )));
    }
    lines.push(Line::raw(""));
    lines.push(Line::from("Services here".fg(ACCENT).bold()));
    lines.push(Line::raw(" Bank [m] · Gear & doctor [g]"));
    if g.city == HOME {
        lines.push(Line::from(" Loan shark [l]").red());
    } else {
        lines.push(Line::from(format!(" Loan shark: only in {}", CITIES[HOME])).dark_gray());
    }
    let p = Paragraph::new(lines).wrap(Wrap { trim: false }).block(Block::bordered().title(" Empire "));
    f.render_widget(p, area);
}

fn draw_log(f: &mut Frame, app: &App, area: Rect) {
    let h = area.height.saturating_sub(2) as usize;
    let log = &app.game.log;
    let start = log.len().saturating_sub(h);
    let lines: Vec<Line> = log[start..]
        .iter()
        .map(|(k, m)| {
            let c = match k {
                LogKind::Info => Color::Gray,
                LogKind::Good => Color::Green,
                LogKind::Bad => Color::Red,
                LogKind::Event => Color::Magenta,
            };
            Line::from(m.clone()).fg(c)
        })
        .collect();
    f.render_widget(Paragraph::new(lines).block(Block::bordered().title(" News ")), area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let hint = match &app.mode {
        _ if app.game.is_over() => "[n] new game  [q] quit",
        _ if app.game.encounter.is_some() => "[f] fight  [r] run  [s] surrender",
        Mode::Normal => "↑↓ select  [b]uy [s]ell  [t]ravel [r]est  [d]eposit/[w]ithdraw stash  [p] ship  [m]oney [l]oan [g]ear  [?] help [q]uit",
        Mode::Qty { .. } => "type a number · Enter (empty = max) · Esc cancel",
        Mode::PickCity { .. } => "↑↓ or 1-6 · Enter choose · Esc cancel",
        Mode::Bank => "[d]eposit  [w]ithdraw  Esc",
        Mode::Shark => "[b]orrow  [r]epay  Esc",
        Mode::Shop { .. } => "↑↓ select · Enter buy · Esc",
        Mode::Help => "any key to close",
        Mode::ConfirmQuit => "[y] quit  [r] retire & score  any other key: keep playing",
    };
    f.render_widget(Paragraph::new(hint).dark_gray(), area);
}

fn popup(f: &mut Frame, w: u16, h: u16, title: &str) -> Rect {
    let a = f.area();
    let w = w.min(a.width);
    let h = h.min(a.height);
    let r = Rect { x: a.x + (a.width - w) / 2, y: a.y + (a.height - h) / 2, width: w, height: h };
    f.render_widget(Clear, r);
    let block = Block::bordered().title(format!(" {title} ").bold().fg(ACCENT)).border_style(Style::new().fg(ACCENT));
    let inner = block.inner(r);
    f.render_widget(block, r);
    inner
}

fn draw_modal(f: &mut Frame, app: &App) {
    let g = &app.game;
    match &app.mode {
        Mode::Normal => {}
        Mode::Qty { action, input, max } => {
            let (title, what) = match action {
                QtyAction::Buy(d) => ("Buy", format!("How many {} at {}?", DRUGS[*d].name, money(g.prices[*d].unwrap_or(0)))),
                QtyAction::Sell(d) => ("Sell", format!("How many {} at {}?", DRUGS[*d].name, money(g.prices[*d].unwrap_or(0)))),
                QtyAction::Stash(d) => ("Stash", format!("Leave how many {} in the {} stash?", DRUGS[*d].name, CITIES[g.city])),
                QtyAction::Unstash(d) => ("Stash", format!("Take how many {} from the stash?", DRUGS[*d].name)),
                QtyAction::Ship(d, c) => ("Courier", format!(
                    "Ship how many {} to {}? ({}/unit, {}% risk)",
                    DRUGS[*d].name, CITIES[*c], money(game::SHIP_COST_PER_UNIT), game::SHIP_LOSS_PCT
                )),
                QtyAction::BankDeposit => ("Bank", "Deposit how much?".into()),
                QtyAction::BankWithdraw => ("Bank", "Withdraw how much?".into()),
                QtyAction::Borrow => ("Loan shark", format!("Borrow how much? ({}%/day interest)", game::DEBT_INTEREST_PCT)),
                QtyAction::Repay => ("Loan shark", "Repay how much?".into()),
            };
            let money_action = matches!(
                action,
                QtyAction::BankDeposit | QtyAction::BankWithdraw | QtyAction::Borrow | QtyAction::Repay
            );
            let max_s = if money_action { money(*max) } else { max.to_string() };
            let inner = popup(f, 60, 6, title);
            let p = Paragraph::new(vec![
                Line::raw(what),
                Line::from(vec![Span::raw("> "), Span::raw(input.clone()).bold(), Span::raw("█").fg(ACCENT)]),
                Line::from(format!("Enter with nothing typed = max ({max_s})")).dark_gray(),
            ])
            .wrap(Wrap { trim: false });
            f.render_widget(p, inner);
        }
        Mode::PickCity { purpose, sel } => {
            let title = match purpose {
                CityPurpose::Travel => format!("Travel (fare {})", money(game::FARE)),
                CityPurpose::Ship(d) => format!("Ship {} to…", DRUGS[*d].name),
            };
            let inner = popup(f, 40, CITIES.len() as u16 + 2, &title);
            let items: Vec<ListItem> = CITIES
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let mut s = format!("{} {}", i + 1, c);
                    if i == g.city {
                        s.push_str("  (here)");
                    }
                    if i == HOME {
                        s.push_str("  $");
                    }
                    let item = ListItem::new(s);
                    if i == g.city { item.dark_gray() } else { item }
                })
                .collect();
            let list = List::new(items).highlight_style(Style::new().bg(Color::DarkGray).bold()).highlight_symbol("▶ ");
            let mut st = ListState::default().with_selected(Some(*sel));
            f.render_stateful_widget(list, inner, &mut st);
        }
        Mode::Bank => {
            let inner = popup(f, 46, 6, "Bank");
            let p = Paragraph::new(vec![
                Line::raw(format!("Balance: {}   Cash: {}", money(g.bank), money(g.cash))),
                Line::from(format!("Pays {}% per day. Safe from muggers & cops.", game::BANK_INTEREST_PCT)).dark_gray(),
                Line::raw(""),
                Line::raw("[d] deposit   [w] withdraw   [Esc] leave"),
            ]);
            f.render_widget(p, inner);
        }
        Mode::Shark => {
            let inner = popup(f, 50, 6, "Loan shark");
            let p = Paragraph::new(vec![
                Line::raw(format!("You owe {}. Interest: {}% per day.", money(g.debt), game::DEBT_INTEREST_PCT)),
                Line::from(format!("He'll lend up to {} more.", money(g.max_borrow()))).dark_gray(),
                Line::raw(""),
                Line::raw("[b] borrow   [r] repay   [Esc] leave"),
            ]);
            f.render_widget(p, inner);
        }
        Mode::Shop { sel } => {
            let inner = popup(f, 56, 9, "Gear & back-alley doctor");
            let mut items: Vec<ListItem> = WEAPONS
                .iter()
                .enumerate()
                .skip(1)
                .map(|(i, w)| {
                    let owned = if i <= g.weapon { "  ✓" } else { "" };
                    ListItem::new(format!(
                        "{:<14} {:>8}  dmg {}-{}, {}% acc{owned}",
                        w.name, money(w.price), w.dmg.0, w.dmg.1, w.accuracy
                    ))
                })
                .collect();
            items.push(ListItem::new(format!(
                "{:<14} {:>8}  halves damage{}",
                "Kevlar vest", money(game::ARMOR_PRICE), if g.armor { "  ✓" } else { "" }
            )));
            items.push(ListItem::new(format!(
                "{:<14} {:>8}  +{} capacity", "Bigger coat", money(g.coat_price()), game::COAT_STEP
            )));
            items.push(ListItem::new(format!("{:<14} {:>8}  restore health", "Doctor", money(g.heal_price()))));
            let list = List::new(items).highlight_style(Style::new().bg(Color::DarkGray).bold()).highlight_symbol("▶ ");
            let mut st = ListState::default().with_selected(Some(*sel));
            f.render_stateful_widget(list, inner, &mut st);
        }
        Mode::Help => {
            let inner = popup(f, 72, 22, "How to play");
            let text = vec![
                Line::raw("Buy low, sell high. You have 30 days to pay off the loan shark"),
                Line::raw("and build the biggest fortune you can. Score = cash + bank − debt."),
                Line::raw(""),
                Line::raw("• Travelling costs a day and the fare. Prices change every day,"),
                Line::raw("  and news events can crash or spike a price."),
                Line::raw("• Rest [r] to lay low for a day: no fare, half the cop risk,"),
                Line::raw("  but debt interest still grows."),
                Line::raw("• Green prices are bargains, red ones are spikes."),
                Line::raw("• Debt grows 8% a day. The shark lives in Port Halcyon."),
                Line::raw("• Every city has a stash: leave goods and come back later."),
                Line::raw("• Couriers [p] carry goods to another city's stash in 1-3 days,"),
                Line::raw("  for a fee and a small risk of vanishing."),
                Line::raw("• The fuller your coat, the likelier the cops notice you."),
                Line::raw("  Fight (needs a gun), run, or surrender your goods."),
                Line::raw("• Goods you still hold at the end are worth nothing."),
                Line::raw(""),
                Line::from("Ranks: Street Runner → Corner Hustler → Dealer → Supplier → Boss → Kingpin").fg(ACCENT),
            ];
            f.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), inner);
        }
        Mode::ConfirmQuit => {
            let inner = popup(f, 50, 5, "Quit?");
            f.render_widget(
                Paragraph::new(vec![
                    Line::raw("[y] quit without scoring"),
                    Line::raw("[r] retire now and record your score"),
                    Line::raw("any other key: back to the streets"),
                ]),
                inner,
            );
        }
    }
}

fn draw_encounter(f: &mut Frame, app: &App) {
    let g = &app.game;
    let enc = g.encounter.as_ref().unwrap();
    let inner = popup(f, 54, 9, "COPS!");
    let cops: String = enc.cops.iter().map(|hp| format!("[{hp:>2}hp] ")).collect();
    let mut lines = vec![
        Line::from(format!("{} cop(s) on your tail", enc.cops.len())).red().bold(),
        Line::raw(cops),
        Line::raw(format!("Your health: {}   Gun: {}", g.health, WEAPONS[g.weapon].name)),
        Line::raw(""),
    ];
    let start = g.log.len().saturating_sub(2);
    for (_, m) in &g.log[start..] {
        lines.push(Line::from(m.clone()).dark_gray());
    }
    lines.push(Line::raw("[f] fight   [r] run   [s] surrender").fg(ACCENT));
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

fn draw_game_over(f: &mut Frame, app: &App) {
    let g = &app.game;
    let n_scores = app.final_scores.as_ref().map(|(t, p)| t.len() + p.is_none() as usize).unwrap_or(0);
    let inner = popup(f, 52, 9 + n_scores as u16, "GAME OVER");
    let score = g.net_worth();
    let reason = match g.ended {
        Some(game::EndReason::Dead) => "You died on the streets.",
        Some(game::EndReason::Retired) => "You retired early.",
        _ => "Your 30 days are up.",
    };
    let rank = if g.ended == Some(game::EndReason::Dead) { "Dead" } else { game::rank_for(score) };
    let mut lines = vec![
        Line::raw(reason),
        Line::from(vec![Span::raw("Final net worth: "), Span::raw(money(score)).bold().green()]),
        Line::from(vec![Span::raw("Rank: "), Span::raw(rank).bold().fg(ACCENT)]),
        Line::raw(""),
        Line::from("High scores").bold(),
    ];
    if let Some((table, pos)) = &app.final_scores {
        for (i, s) in table.iter().enumerate() {
            let l = Line::raw(format!("{:>2}. {:>14}  {}", i + 1, money(s.score), s.rank));
            lines.push(if Some(i) == *pos { l.fg(ACCENT).bold() } else { l });
        }
        if pos.is_none() {
            lines.push(Line::from("(you didn't make the list)").dark_gray());
        }
    }
    lines.push(Line::raw(""));
    lines.push(Line::raw("[n] new game   [q] quit").fg(ACCENT));
    f.render_widget(Paragraph::new(lines), inner);
}
