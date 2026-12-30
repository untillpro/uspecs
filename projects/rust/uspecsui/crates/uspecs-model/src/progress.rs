//! How far a product is implemented, as its Scenarios say it: each has a flag, `@implemented` or `@verified`, or none, and how far a use
//! case, a Journey, and a goal is follows from them, the derived `progress` of UseCase and ProductGoal of the format. An item that no
//! Scenario verifies writes it itself, `- progress:`, a use case with no Scenario too, for the whole of it. Nobody marks a goal, and
//! no code is read.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::md::natural;
use crate::model::{Kind, Model};

/// How far a Scenario, a use case, or a goal is, or an item that writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Progress {
    Verified,
    Implemented,
    /// Some of it is, and not all: of a use case or a goal, never of a Scenario.
    Partly,
    /// It has Scenarios, and none of them is flagged.
    Open,
    /// It has no Scenarios, and writes nothing, so that nobody has said how far it is.
    Unknown,
}

impl Progress {
    /// Implemented at least, verified or not.
    pub fn is_done(self) -> bool {
        matches!(self, Progress::Implemented | Progress::Verified)
    }

    /// How far what is made of others is, from how far they are.
    fn of(parts: &[Progress]) -> Progress {
        if parts.iter().all(|&part| part == Progress::Unknown) {
            Progress::Unknown
        } else if parts.iter().all(|&part| part == Progress::Verified) {
            Progress::Verified
        } else if parts.iter().all(|&part| part.is_done()) {
            Progress::Implemented
        } else if parts.iter().any(|&part| part.is_done() || part == Progress::Partly) {
            Progress::Partly
        } else {
            Progress::Open
        }
    }

    /// The same of what its Scenarios say, partly at most when a path of it, `bare`, has none.
    fn of_whole(flags: &[Progress], bare: bool) -> Progress {
        let progress = Progress::of(flags);
        if bare && progress.is_done() { Progress::Partly } else { progress }
    }
}

/// What checks a use case: a Scenario, with the paths and the requirements of the use case that it checks, a step by its path, the first
/// one first; or a path that no Scenario checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub scenario: Option<usize>,
    pub parts: Vec<usize>,
}

/// How far a use case is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseCaseProgress {
    pub progress: Progress,
    /// How many of `total` are implemented, verified or not, and how many verified: its Scenarios, the deferred and the rejected ones not
    /// counted, or the use cases that a Journey goes through.
    pub done: usize,
    pub verified: usize,
    pub total: usize,
    /// Its Scenarios and its paths with none, in the order of its paths, then of its requirements; none for a Journey.
    pub checks: Vec<Check>,
    /// The use cases that a Journey goes through, in the order of its steps; none for another use case.
    pub through: Vec<usize>,
}

impl UseCaseProgress {
    /// How many of its paths have no Scenario.
    pub fn bare_paths(&self) -> usize {
        self.checks.iter().filter(|check| check.scenario.is_none()).count()
    }
}

/// How far a goal is: from its use cases and those of the goals that refine it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalProgress {
    pub progress: Progress,
    /// How many of `counted` are implemented, verified or not.
    pub done: usize,
    /// The use cases that count, its own and those of its sub-goals at any depth, each once, by their IDs; not those of a sub-goal that is
    /// deferred or rejected.
    pub counted: Vec<usize>,
    /// Its own use cases, those that name it, or a requirement that has it upstream, by their IDs: those that count, then those that do
    /// not, the Journeys, the deferred, and the rejected ones.
    pub use_cases: Vec<usize>,
    pub aside: Vec<usize>,
    /// The requirement that a use case of its own names, where it does not name the goal itself.
    pub through: HashMap<usize, usize>,
    /// The goals that refine it, that name it as an upstream, by their IDs.
    pub sub_goals: Vec<usize>,
}

impl Model {
    /// How far an item is: a Scenario by its flag, a use case, or a goal; an item of another kind as it writes it, and none when it
    /// writes nothing, as nothing says it; none for a deferred or a rejected one, as nobody is to implement it.
    pub fn progress_of(&self, item: usize) -> Option<Progress> {
        match self.items[item].kind {
            _ if !self.is_counted(item) => None,
            Kind::Scenario => Some(self.flagged(item)),
            Kind::UseCase => self.use_cases.get(&item).map(|use_case| use_case.progress),
            Kind::ProductGoal => self.goals.get(&item).map(|goal| goal.progress),
            _ => self.written(item),
        }
    }

    /// How far a path of a use case is, from the Scenarios that check it or a step of it, and these; none when none does that counts, and for
    /// a path of a use case that does not count, as for the use case, see [`Model::progress_of`].
    pub fn path_progress(&self, path: usize) -> Option<(Progress, Vec<usize>)> {
        let use_case = self.top(path);
        if !self.is_counted(use_case) {
            return None;
        }
        let checks: Vec<&Check> = self.use_cases.get(&use_case)?.checks.iter().filter(|check| check.parts.contains(&path)).collect();
        let scenarios: Vec<usize> = checks.iter().filter_map(|check| check.scenario).filter(|&scenario| self.is_counted(scenario)).collect();
        let flags: Vec<Progress> = scenarios.iter().map(|&scenario| self.flagged(scenario)).collect();
        (!flags.is_empty()).then(|| (Progress::of_whole(&flags, checks.iter().any(|check| check.scenario.is_none())), scenarios))
    }

    /// Whether an item counts in how far it is, and in how far what is made of it is: not a deferred or a rejected one.
    pub fn is_counted(&self, item: usize) -> bool {
        !matches!(self.items[item].status(), Some("deferred" | "rejected"))
    }

    /// The use cases of no goal, that name none, nor a requirement that has one upstream, as [`GoalProgress`] has those of one.
    pub fn use_cases_of_no_goal(&self) -> GoalProgress {
        let of_goals: Vec<usize> = self.goals.values().flat_map(|goal| goal.use_cases.iter().chain(&goal.aside)).copied().collect();
        self.goal_of(self.use_cases.keys().copied().filter(|use_case| !of_goals.contains(use_case)).collect())
    }

    /// The use cases of the product that count, each once, though it is in several goals: not the Journeys, the deferred, and the rejected.
    pub fn counted_use_cases(&self) -> Vec<usize> {
        self.goal_of(self.use_cases.keys().copied().collect()).use_cases
    }

    fn flagged(&self, scenario: usize) -> Progress {
        match self.items[scenario].flag.as_deref() {
            Some("verified") => Progress::Verified,
            Some(_) => Progress::Implemented,
            None => Progress::Open,
        }
    }

    /// Whether how far an item is, see [`Model::progress_of`], is what it writes itself, and not what Scenarios say: never of a Scenario,
    /// a goal, a Journey, or a use case that a Scenario names.
    pub fn writes_progress(&self, item: usize) -> bool {
        let told = match self.items[item].kind {
            Kind::Scenario | Kind::ProductGoal => true,
            Kind::UseCase => self.items[item].journey || self.use_cases.get(&item).is_some_and(|use_case| use_case.checks.iter().any(|check| check.scenario.is_some())),
            _ => false,
        };
        !told && self.is_counted(item) && self.written(item).is_some()
    }

    /// How far an item says it is itself, `- progress: implemented` or `- progress: verified`, as one that no Scenario verifies writes
    /// it (TraceableItem-BR-5); none for any other word.
    fn written(&self, item: usize) -> Option<Progress> {
        match self.items[item].field("progress")?.value.trim() {
            "verified" => Some(Progress::Verified),
            "implemented" => Some(Progress::Implemented),
            _ => None,
        }
    }

    fn goal_of(&self, mut use_cases: Vec<usize>) -> GoalProgress {
        use_cases.sort_by_cached_key(|&use_case| natural(&self.items[use_case].qid));
        let (use_cases, aside): (Vec<usize>, Vec<usize>) = use_cases.into_iter().partition(|&use_case| !self.items[use_case].journey && self.is_counted(use_case));
        let parts: Vec<Progress> = use_cases.iter().map(|use_case| self.use_cases[use_case].progress).collect();
        let done = parts.iter().filter(|part| part.is_done()).count();
        GoalProgress { progress: Progress::of(&parts), done, counted: use_cases.clone(), use_cases, aside, through: HashMap::new(), sub_goals: Vec::new() }
    }

    /// The items directly downstream of one, by an upstream that they name, as they are, e.g. a step, not its use case.
    fn downstream(&self, item: usize) -> impl Iterator<Item = usize> {
        self.links_in[item].iter().map(|&link| &self.links[link]).filter(|link| link.upstream).map(|link| link.from)
    }

    /// The use cases of a goal of its own: those that name it, themselves or in a part, and, each with that requirement, those that name
    /// themselves a requirement that has the goal upstream, at any distance through the requirements and the rules between.
    fn own_use_cases(&self, goal: usize) -> GoalProgress {
        let named: Vec<usize> = self.downstream(goal).map(|from| self.top(from)).filter(|&from| self.items[from].kind == Kind::UseCase).collect();
        let mut through: HashMap<usize, usize> = HashMap::new();
        let mut seen = vec![goal];
        let mut at = 0;
        while at < seen.len() {
            for from in self.downstream(seen[at]) {
                match self.items[from].kind {
                    Kind::ProductRequirement | Kind::BusinessRule if !seen.contains(&from) => seen.push(from),
                    Kind::UseCase if self.items[seen[at]].kind == Kind::ProductRequirement && !named.contains(&from) => {
                        through.entry(from).or_insert(seen[at]);
                    }
                    _ => {}
                }
            }
            at += 1;
        }
        let mut use_cases: Vec<usize> = named.into_iter().chain(through.keys().copied()).collect();
        use_cases.sort_unstable();
        use_cases.dedup();
        GoalProgress { through, ..self.goal_of(use_cases) }
    }

    /// Works out how far every use case and every goal is, once the items are linked.
    pub(crate) fn measure(&mut self) {
        let parts = self.parts_of_use_cases();
        let mut use_cases: HashMap<usize, UseCaseProgress> = HashMap::new();
        for (&use_case, parts) in parts.iter().filter(|&(&use_case, _)| !self.items[use_case].journey) {
            use_cases.insert(use_case, self.measure_use_case(use_case, parts));
        }
        for &journey in parts.keys().filter(|&&use_case| self.items[use_case].journey) {
            let through = self.through(journey, &parts, &mut vec![journey]);
            let counted: Vec<Progress> = through.iter().filter(|&&use_case| self.is_counted(use_case)).map(|use_case| use_cases[use_case].progress).collect();
            let done = counted.iter().filter(|part| part.is_done()).count();
            let verified = counted.iter().filter(|&&part| part == Progress::Verified).count();
            use_cases.insert(journey, UseCaseProgress { progress: Progress::of(&counted), done, verified, total: counted.len(), checks: Vec::new(), through });
        }
        self.use_cases = use_cases;
        let goals: Vec<usize> = (0..self.items.len()).filter(|&item| self.items[item].kind == Kind::ProductGoal).collect();
        let mut measured: HashMap<usize, GoalProgress> = goals.iter().map(|&goal| (goal, self.own_use_cases(goal))).collect();
        for &goal in &goals {
            let mut sub_goals: Vec<usize> = self.downstream(goal).filter(|&from| self.items[from].kind == Kind::ProductGoal).collect();
            sub_goals.sort_by_cached_key(|&sub| natural(&self.items[sub].qid));
            sub_goals.dedup();
            if let Some(found) = measured.get_mut(&goal) {
                found.sub_goals = sub_goals;
            }
        }
        // Every goal under each, once, whatever circle they are in, an error of `uspecs.py`
        for &goal in &goals {
            let mut under = vec![goal];
            let mut at = 0;
            while at < under.len() {
                let next: Vec<usize> = measured[&under[at]].sub_goals.iter().copied().filter(|&sub| self.is_counted(sub) && !under.contains(&sub)).collect();
                under.extend(next);
                at += 1;
            }
            let of_all = self.goal_of(under.iter().flat_map(|goal| measured[goal].use_cases.iter().copied()).collect::<BTreeSet<usize>>().into_iter().collect());
            let own = &measured[&goal];
            self.goals.insert(goal, GoalProgress { progress: of_all.progress, done: of_all.done, counted: of_all.use_cases, ..own.clone() });
        }
    }

    /// Per use case, its paths, its steps, and its requirements, in the order of its file.
    fn parts_of_use_cases(&self) -> BTreeMap<usize, Vec<usize>> {
        let mut parts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (index, item) in self.items.iter().enumerate() {
            if item.kind == Kind::UseCase {
                parts.entry(index).or_default();
            } else if item.kind.is_part() {
                let top = self.top(index);
                if self.items[top].kind == Kind::UseCase {
                    parts.entry(top).or_default().push(index);
                }
            }
        }
        parts
    }

    /// The use cases that a Journey goes through, by the labels of its ReferenceSteps, each once; those of another Journey in place of it.
    fn through(&self, journey: usize, parts: &BTreeMap<usize, Vec<usize>>, trail: &mut Vec<usize>) -> Vec<usize> {
        let mut through: Vec<usize> = Vec::new();
        for step in parts.get(&journey).into_iter().flatten().filter(|&&part| self.items[part].kind == Kind::ReferenceStep) {
            let named = self.items[*step].target.as_deref().and_then(|target| self.resolve(target)).filter(|&named| self.items[named].kind == Kind::UseCase);
            let Some(named) = named.filter(|named| !trail.contains(named)) else { continue };
            let reached = if self.items[named].journey {
                trail.push(named);
                self.through(named, parts, trail)
            } else {
                vec![named]
            };
            for use_case in reached {
                if !through.contains(&use_case) {
                    through.push(use_case);
                }
            }
        }
        through
    }

    fn measure_use_case(&self, use_case: usize, parts: &[usize]) -> UseCaseProgress {
        // Where a part stands on the page: its paths, the main one first, then its requirements; a Scenario of the use case whole, first
        let paths: Vec<usize> = parts.iter().copied().filter(|&part| self.items[part].kind == Kind::Path).collect();
        let order: Vec<usize> = paths.iter().copied().chain(parts.iter().copied().filter(|&part| self.items[part].kind == Kind::UCRequirement)).collect();
        let place = |part: &usize| order.iter().position(|other| other == part).map_or(0, |at| at + 1);
        // The Scenarios, each with what it checks, a step by its path
        let mut checked: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for &to in std::iter::once(&use_case).chain(parts) {
            for link in self.links_in[to].iter().map(|&link| &self.links[link]).filter(|link| link.upstream && self.items[link.from].kind == Kind::Scenario) {
                let checks = checked.entry(link.from).or_default();
                // A step is of its path in the list, but only a tag of the path itself covers it, see `covered`
                let part = self.items[to].path.unwrap_or(to);
                if part != use_case && !checks.contains(&part) {
                    checks.push(part);
                }
            }
        }
        // A Scenario of the path itself, as `uspecs.py` takes it
        let covered = |path: usize| self.links_in[path].iter().any(|&link| self.links[link].upstream && self.items[self.links[link].from].kind == Kind::Scenario);
        let mut checks: Vec<Check> = checked
            .into_iter()
            .map(|(scenario, mut parts)| {
                parts.sort_by_key(place);
                Check { scenario: Some(scenario), parts }
            })
            .collect();
        checks.extend(paths.iter().copied().filter(|&path| !covered(path)).map(|path| Check { scenario: None, parts: vec![path] }));
        // By the first part, its path with no Scenario of its own after the Scenarios of its steps, then by ID
        checks.sort_by_cached_key(|check| (check.parts.first().map_or(0, place), check.scenario.is_none(), check.scenario.map(|scenario| natural(&self.items[scenario].qid))));
        let flags: Vec<Progress> = checks.iter().filter_map(|check| check.scenario).filter(|&scenario| self.is_counted(scenario)).map(|scenario| self.flagged(scenario)).collect();
        // What its Scenarios say; with no Scenario at all, what it writes itself, for the whole of it
        let named = checks.iter().any(|check| check.scenario.is_some());
        let told = Progress::of_whole(&flags, checks.iter().any(|check| check.scenario.is_none()));
        UseCaseProgress {
            progress: if named { told } else { self.written(use_case).unwrap_or(told) },
            done: flags.iter().filter(|flag| flag.is_done()).count(),
            verified: flags.iter().filter(|&&flag| flag == Progress::Verified).count(),
            total: flags.len(),
            checks,
            through: Vec::new(),
        }
    }
}
