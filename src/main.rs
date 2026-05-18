use std::io::{self, Write};
use std::path::PathBuf;

use zenrpg::{current_day, load_player, save_player, xp_for_next_level, HabitKind, QUEST_TARGET};

fn main() {
    let save_path = PathBuf::from(".zenrpg_save.txt");
    let mut player = load_player(&save_path).unwrap_or_default();

    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        run_non_interactive(&args[1..], &save_path, &mut player);
        return;
    }

    println!("Welcome to zenRPG! Healthy habits power your hero.");
    println!("No punishment, just progression. Keep your streak alive!\n");

    loop {
        print_menu();
        let input = read_line("Choose an option: ");

        match input.trim() {
            "1" => log_habit_interactive(&mut player),
            "2" => print_stats(&player),
            "3" => print_quests(&player),
            "4" => {
                if let Err(err) = save_player(&save_path, &player) {
                    eprintln!("Could not save progression: {err}");
                } else {
                    println!("Progress saved to {}", save_path.display());
                }
                break;
            }
            _ => println!("Please choose 1, 2, 3, or 4."),
        }
    }
}

fn run_non_interactive(args: &[String], save_path: &PathBuf, player: &mut zenrpg::Player) {
    match args.first().map(String::as_str) {
        Some("stats") => print_stats(player),
        Some("quests") => print_quests(player),
        Some("log") => {
            if let Some(habit_input) = args.get(1) {
                let habit = HabitKind::from_input(habit_input);
                let outcome = player.log_habit(current_day(), habit.clone());
                if let Err(err) = save_player(save_path, player) {
                    eprintln!("Could not save progression: {err}");
                    return;
                }

                println!(
                    "Logged {} (+{} XP, streak +{}, quest +{}).",
                    habit.label(),
                    outcome.base_xp,
                    outcome.streak_bonus,
                    outcome.quest_bonus
                );
                print_stats(player);
            } else {
                eprintln!("Usage: zenrpg log <habit>");
            }
        }
        _ => {
            println!("Usage:");
            println!("  zenrpg            # interactive mode");
            println!("  zenrpg log walk   # log a healthy habit");
            println!("  zenrpg stats      # show progression");
            println!("  zenrpg quests     # show quest progress");
        }
    }
}

fn log_habit_interactive(player: &mut zenrpg::Player) {
    println!("\nPick a habit to log:");
    println!("1) Hydration");
    println!("2) Workout");
    println!("3) Sleep");
    println!("4) Walk");
    println!("5) Meditation");
    println!("6) Custom");

    let choice = read_line("Habit #: ");
    let habit = match choice.trim() {
        "1" => HabitKind::Hydration,
        "2" => HabitKind::Workout,
        "3" => HabitKind::Sleep,
        "4" => HabitKind::Walk,
        "5" => HabitKind::Meditation,
        "6" => HabitKind::Custom(read_line("Custom habit name: ").trim().to_string()),
        _ => {
            println!("Unknown habit choice.");
            return;
        }
    };

    let outcome = player.log_habit(current_day(), habit.clone());
    println!(
        "Great job! {} logged. +{} XP, streak bonus +{}, quest bonus +{}.",
        habit.label(),
        outcome.base_xp,
        outcome.streak_bonus,
        outcome.quest_bonus
    );

    print_stats(player);
}

fn print_stats(player: &zenrpg::Player) {
    println!("\n=== Hero Stats ===");
    println!("Name: {}", player.name);
    println!("Level: {}", player.level);
    println!("XP: {}/{}", player.xp, xp_for_next_level(player.level));
    println!("Streak: {} day(s)", player.streak_days);
    println!("Habits logged: {}", player.total_habits);
    println!("Quests completed: {}", player.quests_completed);
    println!();
}

fn print_quests(player: &zenrpg::Player) {
    println!("\n=== Active Quest ===");
    println!("Complete {} healthy habit logs.", QUEST_TARGET);
    println!(
        "Progress: {}/{}",
        QUEST_TARGET - player.quest_remaining(),
        QUEST_TARGET
    );
    println!("Reward: 100 XP");
    println!();
}

fn print_menu() {
    println!("1) Log healthy habit");
    println!("2) Show stats");
    println!("3) Show quests");
    println!("4) Save and exit");
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return String::new();
    }
    input
}
