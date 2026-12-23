//! Should you rewrite it in Rust? An opinion, written as rules that you can read.

/// What hurts today.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pain {
    Nothing,
    Slow,
    Memory,
    Crashes,
    Fashion,
}

/// Where the time goes.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cause {
    Unknown,
    Computing,
    Waiting,
}

/// How good the tests are, so somebody can tell if the new one does the same.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tests {
    None,
    Some,
    Independent,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Team {
    Nobody,
    Learning,
    Fluent,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Today {
    /// C or C++.
    Unsafe,
    /// Python, JavaScript, Ruby.
    Dynamic,
    /// Go, Java, C#.
    Collected,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Project {
    pain: Pain,
    cause: Cause,
    tests: Tests,
    team: Team,
    today: Today,
    /// It changes every week.
    moving: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Verdict {
    No,
    MeasureFirst,
    TestsFirst,
    OnePiece,
    NewCodeOnly,
    Yes,
}

impl Verdict {
    fn name(self) -> &'static str {
        match self {
            Verdict::No => "no",
            Verdict::MeasureFirst => "measure",
            Verdict::TestsFirst => "tests",
            Verdict::OnePiece => "piece",
            Verdict::NewCodeOnly => "new",
            Verdict::Yes => "yes",
        }
    }
}

/// The order matters: the first rule that matches decides.
fn decide(project: Project) -> (Verdict, &'static str) {
    use Verdict::*;
    let Project {
        pain,
        cause,
        tests,
        team,
        today,
        moving,
    } = project;
    match (pain, cause) {
        (Pain::Nothing, _) => (No, "Nothing hurts. A rewrite would only add risk."),
        (Pain::Fashion, _) => (
            No,
            "Wanting to learn Rust is a great reason to write something new, and a bad one to replace something that works.",
        ),
        (Pain::Slow, Cause::Unknown) => (
            MeasureFirst,
            "You do not know where the time goes. A profiler costs an afternoon, and a rewrite costs months.",
        ),
        (Pain::Slow, Cause::Waiting) => (
            No,
            "It waits for a database or a network. In Rust it would wait at exactly the same speed.",
        ),
        (Pain::Crashes, _) if today != Today::Unsafe => (
            No,
            "Your language already takes care of the memory. Those crashes are in the logic, and they would travel with you.",
        ),
        _ if team == Team::Nobody => (
            No,
            "Nobody on the team would be able to maintain it. First learn with something small that can fail.",
        ),
        _ if tests == Tests::None => (
            TestsFirst,
            "Without tests nobody can say if the new one does the same as the old one. Write them first. They are useful even if you never rewrite.",
        ),
        (Pain::Crashes, _) if moving => (
            NewCodeOnly,
            "Leave the old code and write the new parts in Rust. Android did that, and its memory mistakes went down year after year.",
        ),
        (Pain::Slow, _) if today == Today::Dynamic => (
            OnePiece,
            "Take only the part that computes, and call it from what you already have. It is the way of many Python packages.",
        ),
        _ if moving || tests == Tests::Some || team == Team::Learning => (
            OnePiece,
            "Choose one piece with a clear border. If it goes well you will know how much the next one costs.",
        ),
        _ => (
            Yes,
            "It hurts, you know why, the tests do not depend on the language and the team knows Rust. Few projects can say that.",
        ),
    }
}

fn read(input: &str) -> Option<Project> {
    let words: Vec<&str> = input.split(' ').collect();
    let &[pain, cause, tests, team, today, moving] = &words[..] else {
        return None;
    };
    Some(Project {
        pain: match pain {
            "nothing" => Pain::Nothing,
            "slow" => Pain::Slow,
            "memory" => Pain::Memory,
            "crashes" => Pain::Crashes,
            "fashion" => Pain::Fashion,
            _ => return None,
        },
        cause: match cause {
            "unknown" => Cause::Unknown,
            "computing" => Cause::Computing,
            "waiting" => Cause::Waiting,
            _ => return None,
        },
        tests: match tests {
            "none" => Tests::None,
            "some" => Tests::Some,
            "independent" => Tests::Independent,
            _ => return None,
        },
        team: match team {
            "nobody" => Team::Nobody,
            "learning" => Team::Learning,
            "fluent" => Team::Fluent,
            _ => return None,
        },
        today: match today {
            "unsafe" => Today::Unsafe,
            "dynamic" => Today::Dynamic,
            "collected" => Today::Collected,
            _ => return None,
        },
        moving: moving == "moving",
    })
}

labkit::text_demo!(|input: &str| {
    match read(input) {
        Some(project) => {
            let (verdict, reason) = decide(project);
            format!("{}\n{reason}", verdict.name())
        }
        None => "error\nThe calculator did not understand the answers.".to_string(),
    }
});

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn every_project() -> Vec<Project> {
        let mut all = Vec::new();
        for pain in [
            Pain::Nothing,
            Pain::Slow,
            Pain::Memory,
            Pain::Crashes,
            Pain::Fashion,
        ] {
            for cause in [Cause::Unknown, Cause::Computing, Cause::Waiting] {
                for tests in [Tests::None, Tests::Some, Tests::Independent] {
                    for team in [Team::Nobody, Team::Learning, Team::Fluent] {
                        for today in [Today::Unsafe, Today::Dynamic, Today::Collected] {
                            for moving in [false, true] {
                                all.push(Project {
                                    pain,
                                    cause,
                                    tests,
                                    team,
                                    today,
                                    moving,
                                });
                            }
                        }
                    }
                }
            }
        }
        all
    }

    #[test]
    fn it_can_say_everything_and_it_usually_says_no() {
        let mut count = HashMap::new();
        for project in every_project() {
            *count.entry(decide(project).0.name()).or_insert(0) += 1;
        }
        assert_eq!(count.len(), 6, "{count:?}");
        assert_eq!(count.values().sum::<i32>(), 810);
        assert!(count["no"] > 405, "{count:?}");
        assert!(count["yes"] < 30, "{count:?}");
        println!("{count:?}");
    }

    #[test]
    fn it_never_says_yes_without_tests_or_without_a_team() {
        for project in every_project()
            .into_iter()
            .filter(|p| decide(*p).0 == Verdict::Yes)
        {
            assert_eq!(
                (project.tests, project.team),
                (Tests::Independent, Team::Fluent)
            );
        }
    }
}
