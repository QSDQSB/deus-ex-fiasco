use crate::schema::{Fixture, Rule, SourcesFile};
use serde::de::DeserializeOwned;
use std::fs;
use std::path::{Path, PathBuf};

/// Where a registry and its fixtures are on disk.
#[derive(Clone, Debug)]
pub struct SuiteLocation {
    /// Paths in reports are shown relative to this, and implementation paths are resolved against it.
    pub root: PathBuf,
    /// Holds `sources.yaml` and `rules/**.yaml`.
    pub registry_dir: PathBuf,
    /// Holds one fixture per `.yaml` file, at any depth.
    pub fixtures_dir: PathBuf,
}

/// Everything read from a [`SuiteLocation`].
#[derive(Clone, Debug, Default)]
pub struct Suite {
    pub sources: SourcesFile,
    /// Each rule with the file it came from, once per script it applies to:
    /// a general rule listing `alsoIn` appears once for its `ruleset` and once
    /// for each of those scripts ([`Rule::per_script`]). The pair of ruleset
    /// and id is unique; the id alone is not.
    pub rules: Vec<(String, Rule)>,
    /// Each fixture with the file it came from.
    pub fixtures: Vec<(String, Fixture)>,
    /// Files that could not be read as what they claim to be.
    pub problems: Vec<String>,
}

fn yaml_files(dir: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            yaml_files(&path, into);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "yaml")
        {
            into.push(path);
        }
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_saphyr::from_str(&text).map_err(|error| error.to_string())
}

pub fn load_suite(location: &SuiteLocation) -> Suite {
    let shown = |path: &Path| {
        path.strip_prefix(&location.root)
            .unwrap_or(path)
            .display()
            .to_string()
    };
    let mut suite = Suite::default();

    let sources = location.registry_dir.join("sources.yaml");
    match read::<SourcesFile>(&sources) {
        Ok(file) => suite.sources = file,
        Err(error) => suite.problems.push(format!("{}: {error}", shown(&sources))),
    }

    let mut files = Vec::new();
    yaml_files(&location.registry_dir.join("rules"), &mut files);
    for path in files {
        match read::<Vec<Rule>>(&path) {
            Ok(rules) => {
                let general = path.starts_with(location.registry_dir.join("rules/general"));
                for rule in rules {
                    for problem in rule.problems() {
                        suite.problems.push(format!("{}: {problem}", shown(&path)));
                    }
                    if !rule.also_in.is_empty() && !general {
                        suite.problems.push(format!(
                            "{}: rule {} lists alsoIn, but only a general rule (rules/general/) applies to several scripts",
                            shown(&path),
                            rule.id
                        ));
                    }
                    // A general rule is held once per script it applies to
                    // (D-arch-general-rules-per-script).
                    for copy in rule.per_script() {
                        suite.rules.push((shown(&path), copy));
                    }
                }
            }
            Err(error) => suite.problems.push(format!("{}: {error}", shown(&path))),
        }
    }

    let mut files = Vec::new();
    yaml_files(&location.fixtures_dir, &mut files);
    for path in files {
        match read::<Fixture>(&path) {
            Ok(fixture) => {
                let problems = fixture.problems();
                if problems.is_empty() {
                    suite.fixtures.push((shown(&path), fixture));
                }
                for problem in problems {
                    suite.problems.push(format!("{}: {problem}", shown(&path)));
                }
            }
            Err(error) => suite.problems.push(format!("{}: {error}", shown(&path))),
        }
    }
    suite
}
