use std::collections::{BTreeSet, HashMap, VecDeque};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::thread;

use accord_core::{Status, TestId, Verdict};
use accord_phpt::{Malformed, Test, conflict_keys};

use crate::redirect::redirect;
use crate::sandbox::{Sandbox, Support};
use crate::test_run::{self, Extra, Report};
use crate::{Engine, Options, Outcome};

struct Job {
    number: usize,
    id: TestId,
    test: Result<Test, Malformed>,
    conflicts: Vec<String>,
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Job>,
    active: BTreeSet<String>,
}

/// Runs the tests on the engine and returns the outcomes sorted by test ID. `corpus` is
/// the directory that the IDs' paths are relative to. `progress` is called after each test.
pub fn run(
    engine: &Engine,
    options: &Options,
    corpus: &Path,
    tests: Vec<TestId>,
    progress: impl Fn(&Outcome) + Sync,
) -> io::Result<Vec<Outcome>> {
    let support = Support::new(corpus, options.user)?;
    let mut directories = HashMap::new();
    let jobs = tests.into_iter().enumerate().map(|(number, id)| {
        let path = corpus.join(id.path());
        let test = Test::read(&path);
        let conflicts = match &test {
            Ok(test) if test.has("CONFLICTS") => test.conflicts(),
            _ => directory_conflicts(&mut directories, path.parent().unwrap_or(corpus)),
        };
        Job { number, id, test, conflicts }
    });
    // A test that conflicts with "all" runs alone, at the end (lines 1567-1572). So does one that needs
    // much memory.
    let (alone, together): (VecDeque<Job>, _) = jobs.partition(|job| {
        job.conflicts.iter().any(|k| k == "all") || job.test.as_ref().is_ok_and(Test::is_heavy)
    });

    let outcomes = Mutex::new(Vec::new());
    for (waiting, workers) in [(together, options.jobs.max(1)), (alone, 1)] {
        let queue = Mutex::new(Queue { waiting, ..Queue::default() });
        let changed = Condvar::new();
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    while let Some(job) = next(&queue, &changed) {
                        let outcome = run_job(engine, options, &support, corpus, &job);
                        progress(&outcome);
                        outcomes.lock().expect("no panics").push(outcome);
                        queue
                            .lock()
                            .expect("no panics")
                            .active
                            .retain(|k| !job.conflicts.contains(k));
                        changed.notify_all();
                    }
                });
            }
        });
    }
    let mut outcomes = outcomes.into_inner().expect("no panics");
    outcomes.sort_by(|a, b| a.test.cmp(&b.test));
    Ok(outcomes)
}

fn directory_conflicts(known: &mut HashMap<PathBuf, Vec<String>>, dir: &Path) -> Vec<String> {
    let read = || conflict_keys(&fs::read(dir.join("CONFLICTS")).unwrap_or_default());
    known.entry(dir.to_owned()).or_insert_with(read).clone()
}

/// The first waiting test that conflicts with no running one.
fn next(queue: &Mutex<Queue>, changed: &Condvar) -> Option<Job> {
    let mut queue = queue.lock().expect("no panics");
    while !queue.waiting.is_empty() {
        let free = |job: &Job| job.conflicts.iter().all(|k| !queue.active.contains(k));
        if let Some(at) = queue.waiting.iter().position(free) {
            let job = queue.waiting.remove(at)?;
            queue.active.extend(job.conflicts.iter().cloned());
            return Some(job);
        }
        queue = changed.wait(queue).expect("no panics");
    }
    None
}

fn run_job(
    engine: &Engine,
    options: &Options,
    support: &Support,
    corpus: &Path,
    job: &Job,
) -> Outcome {
    let extra = options.environment.of(&job.id);
    let start = Start { engine, options, support, number: job.number };
    let report = match &job.test {
        Ok(test) if test.has("REDIRECTTEST") => redirect(&start, corpus, &job.id, test, extra),
        Ok(test) => start.run(job.id.path(), test, &extra),
        Err(error) => Report::without_run(Status::HarnessError, error.to_string()),
    };
    let leaks = job.test.as_ref().is_ok_and(|t| t.has("XLEAK"));
    Outcome {
        test: job.id.clone(),
        status: report.status,
        verdict: if leaks { Verdict::ZendArtifact } else { Verdict::Unclassified },
        duration_ms: report.duration.as_millis().try_into().unwrap_or(u64::MAX),
        diff: report.note,
        exit_code: report.exit_code,
    }
}

/// What every test of a run has in common.
pub struct Start<'a> {
    pub engine: &'a Engine,
    pub options: &'a Options,
    pub support: &'a Support,
    /// Names the directory, so only one test can use it at a time.
    pub number: usize,
}

impl Start<'_> {
    pub fn sandbox(
        &self,
        path: &str,
        with_tests: bool,
        other: Option<&Path>,
    ) -> Result<Sandbox, String> {
        self.support
            .sandbox(self.number, Path::new(path), with_tests, other)
            .map_err(|e| format!("cannot prepare the test: {e}"))
    }

    pub fn run(&self, path: &str, test: &Test, extra: &Extra) -> Report {
        let name = Path::new(path).file_name().expect("test IDs end with a file name");
        let once = || {
            let sandbox = self.sandbox(path, test.uses_test_files(), extra.redirect.as_deref())?;
            test_run::run(self.engine, self.options, test, name, &sandbox, extra)
        };
        let result = match once() {
            Ok((_, true)) => once(),
            result => result,
        };
        result.map_or_else(
            |error| Report::without_run(Status::HarnessError, error),
            |(report, _)| report,
        )
    }
}
