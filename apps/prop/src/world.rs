//! What a proposition is evaluated against from the terminal or in a
//! fixture: a mock scenario, or a recorded game read through the adapter.

use clocktower_domain::GameConfig;
use clocktower_game_context::TbContext;
use clocktower_propositions::{Bilingual, Scenario, SemanticContext};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// A recorded game as the Grimoire saves it: a JSON object with `config`,
/// `setup` and `log`. Whatever else the file holds (notes, names) is not read.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedGame {
    pub config: GameConfig,
    pub setup: Value,
    pub log: Value,
}

fn both(reasons: &[Bilingual]) -> String {
    reasons
        .iter()
        .map(|reason| format!("{} / {}", reason.en, reason.zh))
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn read_saved(path: &Path) -> Result<SavedGame, String> {
    let shown = path.display();
    let text = fs::read_to_string(path).map_err(|error| format!("{shown}: {error}"))?;
    let mut file: Value =
        serde_json::from_str(&text).map_err(|error| format!("{shown}: {error}"))?;
    let mut take = |key: &str| {
        file.get_mut(key).map(Value::take).ok_or_else(|| {
            format!(
                "{shown}: a saved game has config, setup and log; this file has no {key} / 存档须包含 config、setup 和 log；此文件缺少 {key}"
            )
        })
    };
    let (config, setup, log) = (take("config")?, take("setup")?, take("log")?);
    let config: GameConfig =
        serde_json::from_value(config).map_err(|error| format!("{shown}: config: {error}"))?;
    Ok(SavedGame { config, setup, log })
}

#[derive(Clone, Debug, PartialEq)]
pub enum World {
    Scenario(Box<Scenario>),
    /// A context over a recorded Trouble Brewing game, the present only.
    Game(Box<TbContext>),
}

impl World {
    #[must_use]
    pub fn context(&self) -> &dyn SemanticContext {
        match self {
            World::Scenario(scenario) => scenario.as_ref(),
            World::Game(context) => context.as_ref(),
        }
    }

    pub fn scenario(path: &Path) -> Result<Self, String> {
        let shown = path.display();
        let text = fs::read_to_string(path).map_err(|error| format!("{shown}: {error}"))?;
        let scenario: Scenario =
            serde_saphyr::from_str(&text).map_err(|error| format!("{shown}: {error}"))?;
        scenario
            .check()
            .map_err(|found| format!("{shown}: {}", found.join("; ")))?;
        Ok(World::Scenario(Box::new(scenario)))
    }

    /// The log is replayed into a private copy; the file is only read.
    pub fn game(path: &Path) -> Result<Self, String> {
        let saved = read_saved(path)?;
        let context = TbContext::from_log(&saved.config, &saved.setup, &saved.log)
            .map_err(|reasons| format!("{}: {}", path.display(), both(&reasons)))?;
        Ok(World::Game(Box::new(context)))
    }

    /// A `.json` file is a saved game; anything else is a scenario in YAML.
    pub fn read(path: &Path) -> Result<Self, String> {
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            Self::game(path)
        } else {
            Self::scenario(path)
        }
    }
}
