use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const QUEST_TARGET: u32 = 5;
const STREAK_BONUS_MULTIPLIER: u32 = 2;
const STREAK_BONUS_CAP: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub level: u32,
    pub xp: u32,
    pub total_habits: u32,
    pub streak_days: u32,
    pub last_log_day: Option<u64>,
    pub quest_progress: u32,
    pub quests_completed: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            name: "Hero".to_string(),
            level: 1,
            xp: 0,
            total_habits: 0,
            streak_days: 0,
            last_log_day: None,
            quest_progress: 0,
            quests_completed: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HabitKind {
    Hydration,
    Workout,
    Sleep,
    Walk,
    Meditation,
    Custom(String),
}

impl HabitKind {
    pub fn xp_value(&self) -> u32 {
        match self {
            HabitKind::Hydration => 20,
            HabitKind::Workout => 50,
            HabitKind::Sleep => 40,
            HabitKind::Walk => 30,
            HabitKind::Meditation => 35,
            HabitKind::Custom(_) => 25,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            HabitKind::Hydration => "Hydration",
            HabitKind::Workout => "Workout",
            HabitKind::Sleep => "Sleep",
            HabitKind::Walk => "Walk",
            HabitKind::Meditation => "Meditation",
            HabitKind::Custom(_) => "Custom",
        }
    }

    pub fn from_input(input: &str) -> Self {
        match input.trim().to_lowercase().as_str() {
            "hydration" | "water" | "drink" => HabitKind::Hydration,
            "workout" | "exercise" | "gym" => HabitKind::Workout,
            "sleep" => HabitKind::Sleep,
            "walk" | "steps" => HabitKind::Walk,
            "meditation" | "meditate" => HabitKind::Meditation,
            _ => HabitKind::Custom(input.trim().to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogOutcome {
    pub base_xp: u32,
    pub streak_bonus: u32,
    pub quest_bonus: u32,
    pub leveled_up: bool,
}

impl Player {
    pub fn log_habit(&mut self, day: u64, habit: HabitKind) -> LogOutcome {
        let level_before = self.level;
        self.total_habits += 1;
        self.quest_progress += 1;

        let base_xp = habit.xp_value();
        let streak_bonus = self.update_streak(day);

        self.add_xp(base_xp + streak_bonus);

        let mut quest_bonus = 0;
        if self.quest_progress >= QUEST_TARGET {
            self.quest_progress -= QUEST_TARGET;
            self.quests_completed += 1;
            quest_bonus = 100;
            self.add_xp(quest_bonus);
        }

        LogOutcome {
            base_xp,
            streak_bonus,
            quest_bonus,
            leveled_up: self.level > level_before,
        }
    }

    fn update_streak(&mut self, day: u64) -> u32 {
        match self.last_log_day {
            None => self.streak_days = 1,
            Some(last_day) if day == last_day => {}
            Some(last_day) if day == last_day + 1 => self.streak_days += 1,
            Some(_) => self.streak_days = 1,
        }

        self.last_log_day = Some(day);
        (self.streak_days * STREAK_BONUS_MULTIPLIER).min(STREAK_BONUS_CAP)
    }

    pub fn add_xp(&mut self, mut amount: u32) {
        while amount > 0 {
            let needed = xp_for_next_level(self.level).saturating_sub(self.xp);
            if amount >= needed {
                self.level += 1;
                self.xp = 0;
                amount -= needed;
            } else {
                self.xp += amount;
                amount = 0;
            }
        }
    }

    pub fn quest_remaining(&self) -> u32 {
        QUEST_TARGET.saturating_sub(self.quest_progress)
    }
}

pub fn xp_for_next_level(level: u32) -> u32 {
    100 + (level.saturating_sub(1) * 50)
}

pub fn current_day() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    now / 86_400
}

pub fn save_player(path: &Path, player: &Player) -> io::Result<()> {
    let last = player
        .last_log_day
        .map(|d| d.to_string())
        .unwrap_or_else(|| "none".to_string());

    let content = format!(
        "name={}\nlevel={}\nxp={}\ntotal_habits={}\nstreak_days={}\nlast_log_day={}\nquest_progress={}\nquests_completed={}\n",
        sanitize_value(&player.name),
        player.level,
        player.xp,
        player.total_habits,
        player.streak_days,
        last,
        player.quest_progress,
        player.quests_completed
    );

    fs::write(path, content)
}

pub fn load_player(path: &Path) -> io::Result<Player> {
    if !path.exists() {
        return Ok(Player::default());
    }

    let content = fs::read_to_string(path)?;
    let mut player = Player::default();

    for line in content.lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key {
                "name" => player.name = unsanitize_value(value),
                "level" => player.level = value.parse().unwrap_or(player.level),
                "xp" => player.xp = value.parse().unwrap_or(player.xp),
                "total_habits" => {
                    player.total_habits = value.parse().unwrap_or(player.total_habits)
                }
                "streak_days" => player.streak_days = value.parse().unwrap_or(player.streak_days),
                "last_log_day" => {
                    player.last_log_day = if value == "none" {
                        None
                    } else {
                        value.parse().ok()
                    }
                }
                "quest_progress" => {
                    player.quest_progress = value.parse().unwrap_or(player.quest_progress)
                }
                "quests_completed" => {
                    player.quests_completed = value.parse().unwrap_or(player.quests_completed)
                }
                _ => {}
            }
        }
    }

    Ok(player)
}

fn sanitize_value(input: &str) -> String {
    input.replace('\\', "\\\\").replace('\n', "\\n")
}

fn unsanitize_value(input: &str) -> String {
    let mut output = String::new();
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => output.push('\n'),
                Some('\\') => output.push('\\'),
                Some(other) => {
                    output.push('\\');
                    output.push(other);
                }
                None => output.push('\\'),
            }
        } else {
            output.push(ch);
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_up_from_xp_gain() {
        let mut player = Player::default();
        player.add_xp(120);

        assert_eq!(player.level, 2);
        assert_eq!(player.xp, 20);
    }

    #[test]
    fn streak_resets_after_break() {
        let mut player = Player::default();
        let first = player.log_habit(10, HabitKind::Walk);
        let second = player.log_habit(11, HabitKind::Walk);
        let third = player.log_habit(13, HabitKind::Walk);

        assert_eq!(first.streak_bonus, 2);
        assert_eq!(second.streak_bonus, 4);
        assert_eq!(third.streak_bonus, 2);
        assert_eq!(player.streak_days, 1);
    }

    #[test]
    fn saves_and_loads_progress() {
        let mut player = Player::default();
        player.name = "Fit\\Hero\nName".to_string();
        player.log_habit(25, HabitKind::Workout);
        player.log_habit(26, HabitKind::Hydration);

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("zenrpg-test-{unique}.save"));

        save_player(&path, &player).expect("save should succeed");
        let loaded = load_player(&path).expect("load should succeed");
        fs::remove_file(path).ok();

        assert_eq!(loaded, player);
    }
}
