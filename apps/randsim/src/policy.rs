//! What the simulator answers: one function per prompt, each a uniform random
//! pick over a sensible subset of what the prompt allows. Near-random on
//! purpose, a baseline to refine. The engine checks every answer; a refused
//! one is tried again with a fresh draw.

use crate::Rng;
use clocktower_domain::Decision;
use clocktower_rulesets::tb::vocabulary::*;
use clocktower_rulesets::tb::{Answer, Prompt};
use std::collections::BTreeSet;

/// How often a living player votes, and a dead one with a vote token.
const VOTE_ALIVE: f64 = 0.6;
const VOTE_DEAD: f64 = 0.1;
/// How often, once a day, a living Slayer who has not shot shoots, and how
/// often someone else claims a shot.
const SLAYER_SHOOTS: f64 = 0.15;
const BLUFF_SHOT: f64 = 0.01;
/// How often the Imp attacks itself while a Minion is alive.
const IMP_SELF_KILL: f64 = 0.05;

/// What the simulator's players remember across decisions.
#[derive(Default)]
pub struct Memory {
    fortune_pairs: BTreeSet<[PlayerId; 2]>,
    shot: BTreeSet<PlayerId>,
    /// The day the plan below is for.
    day: u32,
    shot_rolled: bool,
    planned: usize,
    nominated: usize,
}

impl Memory {
    /// Remember what an accepted answer did.
    pub fn note(&mut self, prompt: &Prompt, answer: &Answer) {
        match (prompt, answer) {
            (_, Answer::Slayer(SlayerAnswer::SlayerShot { player, .. })) => {
                self.shot.insert(player.clone());
            }
            (_, Answer::Nomination(NominationAnswer::Nominated { .. })) => self.nominated += 1,
            (_, Answer::FortuneTeller(FortuneTellerAnswer::FortuneTellerChose { players })) => {
                self.fortune_pairs.insert(sorted(players));
            }
            _ => {}
        }
    }

    fn plan_day(&mut self, rng: &mut Rng, day: u32) {
        if self.day != day {
            self.day = day;
            self.shot_rolled = false;
            self.nominated = 0;
            // Usually one or two nominations, so that most days end in an execution.
            self.planned = match rng.below(20) {
                0 => 0,
                1..=10 => 1,
                _ => 2,
            };
        }
    }
}

fn sorted(pair: &[PlayerId; 2]) -> [PlayerId; 2] {
    let mut pair = pair.clone();
    pair.sort();
    pair
}

fn living(view: &View) -> BTreeSet<PlayerId> {
    view.players
        .iter()
        .filter(|p| p.life == Life::Alive)
        .map(|p| p.player.clone())
        .collect()
}

/// `options` narrowed to living players other than `not`, or all of
/// `options` if that leaves none.
fn living_options(view: &View, options: &[PlayerId], not: Option<&PlayerId>) -> Vec<PlayerId> {
    let alive = living(view);
    let narrowed: Vec<PlayerId> = options
        .iter()
        .filter(|p| alive.contains(*p) && Some(*p) != not)
        .cloned()
        .collect();
    if narrowed.is_empty() {
        options.to_vec()
    } else {
        narrowed
    }
}

/// The answer to `decision`, or `None` when the prompt leaves nothing to pick.
pub fn answer(
    rng: &mut Rng,
    memory: &mut Memory,
    view: &View,
    decision: &Decision<Prompt>,
) -> Option<Answer> {
    match &decision.prompt {
        Prompt::Phase(p) => phase(rng, p).map(Answer::Phase),
        Prompt::Nomination(p) => nomination(rng, memory, view, p),
        Prompt::Vote(p) => Some(Answer::Vote(vote(rng, view, p))),
        Prompt::Poisoner(p) => poisoner(rng, view, p).map(Answer::Poisoner),
        Prompt::Empath(p) => empath(rng, p).map(Answer::Empath),
        Prompt::Spy(p) => spy(rng, p).map(Answer::Spy),
        Prompt::Chef(p) => chef(rng, p).map(Answer::Chef),
        Prompt::Investigator(p) => investigator(rng, view, p).map(Answer::Investigator),
        Prompt::Recluse(p) => recluse(rng, p).map(Answer::Recluse),
        Prompt::Washerwoman(p) => washerwoman(rng, view, p).map(Answer::Washerwoman),
        Prompt::Librarian(p) => librarian(rng, view, p).map(Answer::Librarian),
        Prompt::Imp(p) => imp(rng, view, p).map(Answer::Imp),
        Prompt::Monk(p) => monk(rng, view, p).map(Answer::Monk),
        Prompt::Butler(p) => butler(rng, view, p).map(Answer::Butler),
        Prompt::Undertaker(p) => undertaker(rng, p).map(Answer::Undertaker),
        Prompt::Ravenkeeper(p) => ravenkeeper(rng, p).map(Answer::Ravenkeeper),
        Prompt::Ability(p) => Some(Answer::Ability(ability(rng, p))),
        Prompt::ScarletWoman(p) => Some(Answer::ScarletWoman(scarlet_woman(p))),
        Prompt::Mayor(p) => Some(Answer::Mayor(mayor(rng, p))),
        Prompt::FortuneTeller(p) => fortune_teller(rng, memory, view, p).map(Answer::FortuneTeller),
        Prompt::GameEnd(p) => Some(Answer::GameEnd(game_end(rng, p))),
        Prompt::Override(p) => Some(Answer::Override(show_change(p))),
    }
}

fn phase(rng: &mut Rng, prompt: &PhasePrompt) -> Option<PhaseAnswer> {
    Some(match prompt {
        PhasePrompt::CloseEyes { .. } => PhaseAnswer::EyesClosed,
        PhasePrompt::ShowMinionInfo { .. } => PhaseAnswer::MinionInfoShown,
        PhasePrompt::ShowDemonInfo { options, .. } => {
            let mut bluffs = options.clone();
            rng.shuffle(&mut bluffs);
            bluffs.truncate(3);
            PhaseAnswer::DemonInfoShown { bluffs }
        }
    })
}

/// The Slayer as the players see it: whoever is, or thinks they are, the
/// Slayer.
fn slayers(view: &View) -> Vec<PlayerId> {
    view.players
        .iter()
        .filter(|p| {
            let thinks = p.thinks.as_ref().map_or(&p.character, |t| &t.0);
            thinks.0 == "slayer"
        })
        .map(|p| p.player.clone())
        .collect()
}

/// Once a day, before nominations: maybe a Slayer shot.
fn shot(rng: &mut Rng, memory: &mut Memory, view: &View) -> Option<Answer> {
    if memory.shot_rolled {
        return None;
    }
    memory.shot_rolled = true;
    let alive: Vec<PlayerId> = living(view).into_iter().collect();
    let slayers = slayers(view);
    let shooter = slayers
        .into_iter()
        .find(|s| alive.contains(s) && !memory.shot.contains(s))
        .filter(|_| rng.chance(SLAYER_SHOOTS))
        .or_else(|| rng.pick(&alive).filter(|_| rng.chance(BLUFF_SHOT)))?;
    let targets: Vec<PlayerId> = alive.into_iter().filter(|p| *p != shooter).collect();
    let target = rng.pick(&targets)?;
    Some(Answer::Slayer(SlayerAnswer::SlayerShot {
        player: shooter,
        target,
    }))
}

fn nomination(
    rng: &mut Rng,
    memory: &mut Memory,
    view: &View,
    prompt: &NominationPrompt,
) -> Option<Answer> {
    let day = match view.phase {
        PhaseView::Day { number } => number,
        PhaseView::Setup | PhaseView::Night { .. } => 0,
    };
    memory.plan_day(rng, day);
    let answer = match prompt {
        NominationPrompt::OpenNominations { .. } => {
            if let Some(shot) = shot(rng, memory, view) {
                return Some(shot);
            }
            NominationAnswer::OpenNominations
        }
        NominationPrompt::NominationsOpen {
            nominators,
            nominees,
            ..
        } => match (rng.pick(nominators), rng.pick(nominees)) {
            (Some(nominator), Some(nominee)) if memory.nominated < memory.planned => {
                NominationAnswer::Nominated { nominator, nominee }
            }
            _ => NominationAnswer::CloseNominations,
        },
    };
    Some(Answer::Nomination(answer))
}

fn vote(rng: &mut Rng, view: &View, prompt: &VotePrompt) -> VoteAnswer {
    let VotePrompt::RecordVote { may_vote, .. } = prompt;
    let alive = living(view);
    let raised: Vec<PlayerId> = may_vote
        .iter()
        .filter(|p| {
            rng.chance(if alive.contains(*p) {
                VOTE_ALIVE
            } else {
                VOTE_DEAD
            })
        })
        .cloned()
        .collect();
    // The simulator's discipline, not the engine's (it cannot see a hand): a
    // Butler raises their hand only if their Master's hand is up in this vote.
    let butlers: BTreeSet<&PlayerId> = view
        .players
        .iter()
        .filter(|p| p.character.0 == "butler")
        .map(|p| &p.player)
        .collect();
    let master_votes = |butler: &PlayerId| {
        view.players.iter().any(|p| {
            raised.contains(&p.player)
                && p.statuses
                    .iter()
                    .any(|s| s.kind == StatusKind::Master && s.by.as_ref() == Some(butler))
        })
    };
    let voters = raised
        .iter()
        .filter(|v| !butlers.contains(v) || master_votes(v))
        .cloned()
        .collect();
    VoteAnswer::Voted { voters }
}

fn poisoner(rng: &mut Rng, view: &View, prompt: &PoisonerPrompt) -> Option<PoisonerAnswer> {
    let PoisonerPrompt::PoisonerChooses { options, .. } = prompt;
    let target = rng.pick(&living_options(view, options, None))?;
    Some(PoisonerAnswer::PoisonerChose { target })
}

fn empath(rng: &mut Rng, prompt: &EmpathPrompt) -> Option<EmpathAnswer> {
    let EmpathPrompt::EmpathLearns { options, .. } = prompt;
    Some(EmpathAnswer::EmpathShown {
        number: rng.pick(options)?,
    })
}

fn spy(rng: &mut Rng, prompt: &SpyPrompt) -> Option<SpyAnswer> {
    Some(match prompt {
        SpyPrompt::ShowSpyGrimoire { options, .. } => SpyAnswer::SpyShownGrimoire {
            shown: rng.pick(options)?,
        },
        SpyPrompt::SpyAlignmentRegistration { options, .. } => SpyAnswer::SpyRegisteredAlignment {
            alignment: rng.pick(options)?,
        },
        SpyPrompt::SpyCharacterRegistration { options, .. } => SpyAnswer::SpyRegisteredCharacter {
            character: rng.pick(options)?,
        },
    })
}

fn chef(rng: &mut Rng, prompt: &ChefPrompt) -> Option<ChefAnswer> {
    Some(match prompt {
        ChefPrompt::ChefToldBeforehand { .. } => ChefAnswer::ChefToldBeforehand {
            told: rng.chance(0.5),
        },
        ChefPrompt::ChefLearns { options, .. } => ChefAnswer::ChefShown {
            number: rng.pick(options)?,
        },
    })
}

/// One of the prompt's marked players with one of their characters, and any
/// other player marked WRONG; `None` for the "none" answer, which `none`
/// says is allowed.
fn one_of_two(
    rng: &mut Rng,
    view: &View,
    options: &[OneOfTwoOption],
    none: bool,
) -> Option<Option<OneOfTwo>> {
    let index = rng.below(options.len() + usize::from(none));
    let Some(option) = options.get(index) else {
        return Some(None);
    };
    let others: Vec<PlayerId> = view
        .players
        .iter()
        .map(|p| p.player.clone())
        .filter(|p| *p != option.marked)
        .collect();
    Some(Some(OneOfTwo {
        marked: option.marked.clone(),
        wrong: rng.pick(&others)?,
        character: rng.pick(&option.characters)?,
    }))
}

fn investigator(
    rng: &mut Rng,
    view: &View,
    prompt: &InvestigatorPrompt,
) -> Option<InvestigatorAnswer> {
    Some(match prompt {
        InvestigatorPrompt::InvestigatorLearns {
            options,
            no_minions,
            ..
        } => match one_of_two(rng, view, options, *no_minions)? {
            Some(shown) => InvestigatorAnswer::InvestigatorShown { shown },
            None => InvestigatorAnswer::InvestigatorShownNoMinions,
        },
        InvestigatorPrompt::SpyMinionRegistration { options, .. } => {
            InvestigatorAnswer::SpyRegisteredMinion {
                registered: rng.pick(options)?,
            }
        }
    })
}

fn recluse(rng: &mut Rng, prompt: &ReclusePrompt) -> Option<RecluseAnswer> {
    Some(match prompt {
        ReclusePrompt::RecluseAlignmentRegistration { options, .. } => {
            RecluseAnswer::RecluseRegisteredAlignment {
                alignment: rng.pick(options)?,
            }
        }
        ReclusePrompt::RecluseCharacterRegistration { options, .. } => {
            RecluseAnswer::RecluseRegisteredCharacter {
                character: rng.pick(options)?,
            }
        }
    })
}

fn washerwoman(
    rng: &mut Rng,
    view: &View,
    prompt: &WasherwomanPrompt,
) -> Option<WasherwomanAnswer> {
    let WasherwomanPrompt::WasherwomanLearns { options, .. } = prompt;
    let shown = one_of_two(rng, view, options, false)??;
    Some(WasherwomanAnswer::WasherwomanShown { shown })
}

fn librarian(rng: &mut Rng, view: &View, prompt: &LibrarianPrompt) -> Option<LibrarianAnswer> {
    let LibrarianPrompt::LibrarianLearns { options, zero, .. } = prompt;
    Some(match one_of_two(rng, view, options, *zero)? {
        Some(shown) => LibrarianAnswer::LibrarianShown { shown },
        None => LibrarianAnswer::LibrarianShownZero,
    })
}

fn imp(rng: &mut Rng, view: &View, prompt: &ImpPrompt) -> Option<ImpAnswer> {
    Some(match prompt {
        ImpPrompt::ImpChooses { imp, options } => {
            let minions = crate::script("minion");
            let minion_alive = view
                .players
                .iter()
                .any(|p| p.life == Life::Alive && minions.contains(&p.character.0));
            let target = if minion_alive && options.contains(imp) && rng.chance(IMP_SELF_KILL) {
                imp.clone()
            } else {
                rng.pick(&living_options(view, options, Some(imp)))?
            };
            ImpAnswer::ImpAttacked { target }
        }
        ImpPrompt::ChooseNewImp { options, .. } => ImpAnswer::NewImpChosen {
            player: rng.pick(options)?,
        },
        ImpPrompt::ShowNewImp { .. } => ImpAnswer::NewImpShown,
    })
}

fn monk(rng: &mut Rng, view: &View, prompt: &MonkPrompt) -> Option<MonkAnswer> {
    let MonkPrompt::MonkChooses { monk, options } = prompt;
    let target = rng.pick(&living_options(view, options, Some(monk)))?;
    Some(MonkAnswer::MonkChose { target })
}

fn butler(rng: &mut Rng, view: &View, prompt: &ButlerPrompt) -> Option<ButlerAnswer> {
    let ButlerPrompt::ButlerChooses { butler, options } = prompt;
    let target = rng.pick(&living_options(view, options, Some(butler)))?;
    Some(ButlerAnswer::ButlerChose { target })
}

fn undertaker(rng: &mut Rng, prompt: &UndertakerPrompt) -> Option<UndertakerAnswer> {
    Some(match prompt {
        UndertakerPrompt::UndertakerLearns { options, .. } => UndertakerAnswer::UndertakerShown {
            character: rng.pick(options)?,
        },
        UndertakerPrompt::UndertakerShowNothing { .. } => UndertakerAnswer::UndertakerShownNothing,
    })
}

fn ravenkeeper(rng: &mut Rng, prompt: &RavenkeeperPrompt) -> Option<RavenkeeperAnswer> {
    Some(match prompt {
        RavenkeeperPrompt::RavenkeeperChooses {
            ravenkeeper,
            options,
        } => {
            let others: Vec<PlayerId> = options
                .iter()
                .filter(|p| *p != ravenkeeper)
                .cloned()
                .collect();
            RavenkeeperAnswer::RavenkeeperChose {
                target: rng.pick(&others).or_else(|| rng.pick(options))?,
            }
        }
        RavenkeeperPrompt::RavenkeeperLearns { options, .. } => {
            RavenkeeperAnswer::RavenkeeperShown {
                character: rng.pick(options)?,
            }
        }
    })
}

fn ability(rng: &mut Rng, prompt: &AbilityPrompt) -> AbilityAnswer {
    match prompt {
        AbilityPrompt::ChooseDeathTriggerTiming {
            night_order_place_open,
            ..
        } => {
            let timing = if *night_order_place_open && rng.chance(0.5) {
                DeathTriggerTiming::AtNightOrderPlace
            } else {
                DeathTriggerTiming::AtOnce
            };
            AbilityAnswer::DeathTriggerTimingChosen { timing }
        }
        AbilityPrompt::OrderInformationAbilities { players, .. } => {
            let mut order = players.clone();
            rng.shuffle(&mut order);
            AbilityAnswer::InformationAbilitiesOrdered { order }
        }
    }
}

fn scarlet_woman(prompt: &ScarletWomanPrompt) -> ScarletWomanAnswer {
    let ScarletWomanPrompt::ShowScarletWomanDemon { .. } = prompt;
    ScarletWomanAnswer::ScarletWomanShownDemon
}

fn mayor(rng: &mut Rng, prompt: &MayorPrompt) -> MayorAnswer {
    let MayorPrompt::MayorWouldDie { options, .. } = prompt;
    match options.get(rng.below(options.len() + 1)) {
        Some(player) => MayorAnswer::SubstituteDies {
            player: player.clone(),
        },
        None => MayorAnswer::MayorDies,
    }
}

fn fortune_teller(
    rng: &mut Rng,
    memory: &Memory,
    view: &View,
    prompt: &FortuneTellerPrompt,
) -> Option<FortuneTellerAnswer> {
    Some(match prompt {
        FortuneTellerPrompt::ChooseRedHerring { options, .. } => {
            FortuneTellerAnswer::RedHerringChosen {
                player: rng.pick(options)?,
            }
        }
        FortuneTellerPrompt::FortuneTellerChooses { options, .. } => {
            let alive = living_options(view, options, None);
            let mut pairs: Vec<[PlayerId; 2]> = Vec::new();
            for (i, a) in alive.iter().enumerate() {
                for b in &alive[i + 1..] {
                    pairs.push(sorted(&[a.clone(), b.clone()]));
                }
            }
            let fresh: Vec<[PlayerId; 2]> = pairs
                .iter()
                .filter(|pair| !memory.fortune_pairs.contains(*pair))
                .cloned()
                .collect();
            FortuneTellerAnswer::FortuneTellerChose {
                players: rng.pick(&fresh).or_else(|| rng.pick(&pairs))?,
            }
        }
        FortuneTellerPrompt::FortuneTellerLearns { options, .. } => {
            FortuneTellerAnswer::FortuneTellerShown {
                result: rng.pick(options)?,
            }
        }
    })
}

fn game_end(rng: &mut Rng, prompt: &GameEndPrompt) -> GameEndAnswer {
    match prompt {
        GameEndPrompt::AnnounceWin { .. } => GameEndAnswer::WinAnnounced,
        GameEndPrompt::PendingAtWin { .. } => {
            if rng.chance(0.5) {
                GameEndAnswer::ResolvePendingFirst
            } else {
                GameEndAnswer::EndNow
            }
        }
    }
}

fn show_change(prompt: &OverridePrompt) -> OverrideAnswer {
    let OverridePrompt::ShowChange { .. } = prompt;
    OverrideAnswer::ChangeShown
}
