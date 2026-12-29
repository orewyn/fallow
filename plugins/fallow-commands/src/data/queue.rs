//! The commands that run: an entity or a storage is read a tick later, and a command waits
//! for the earlier ones that change what it reads, so that each sees what the last did.

use orewyn::nbt_data::{Compound, Tag};
use orewyn::prelude::*;

use super::spot::{DataSpot, read_block};
use super::{DataDone, DataJob};

/// The name of the timer that [`DataJobs::next_tick`] answers.
const TIMER: &str = "data-written";

/// The data of an entity or a storage, once its read is asked.
#[derive(Debug)]
enum Read {
    Waits(Ticket),
    Here(Result<Compound, Error>),
}

#[derive(Debug)]
struct Entry<K> {
    job: DataJob,
    key: K,
    started: bool,
    target: Option<Read>,
    source: Option<Read>,
}

/// The `/data` commands of a plugin. `K` is what the plugin answers each one with.
///
/// The plugin calls [`answer`](Self::answer) from `#[orewyn::data_read]` and
/// [`next_tick`](Self::next_tick) from `#[orewyn::timer]`.
#[derive(Debug)]
pub struct DataJobs<K> {
    jobs: Vec<Entry<K>>,
    /// The blocks that changed in this tick: the world shows the change from the next one.
    written: Vec<(DataSpot, Compound)>,
}

impl<K> Default for DataJobs<K> {
    fn default() -> Self {
        Self {
            jobs: Vec::new(),
            written: Vec::new(),
        }
    }
}

impl<K> DataJobs<K> {
    /// Whether the job cannot run in this call: it reads an entity or a storage, or an
    /// earlier job comes first.
    #[must_use]
    pub fn waits(&self, job: &DataJob) -> bool {
        job.target.target().is_some()
            || job.source().is_some_and(|s| s.target().is_some())
            || self.jobs.iter().any(|earlier| before(&earlier.job, job))
    }

    /// Runs a job that does not [`wait`](Self::waits).
    ///
    /// # Errors
    ///
    /// When the command cannot be done, with vanilla's message.
    pub fn run(&mut self, ctx: &mut Ctx, job: &DataJob) -> Result<DataDone, Error> {
        self.execute(ctx, job, None, None)
    }

    /// Keeps a job that waits, and asks for what it can read now. Its end comes from
    /// [`answer`](Self::answer).
    pub fn push(
        &mut self,
        ctx: &mut Ctx,
        job: DataJob,
        key: K,
    ) -> Vec<(K, Result<DataDone, Error>)> {
        self.jobs.push(Entry {
            job,
            key,
            started: false,
            target: None,
            source: None,
        });
        self.advance(ctx)
    }

    /// Takes the answer of a read and runs the jobs that it lets run.
    pub fn answer(
        &mut self,
        ctx: &mut Ctx,
        reply: &Answer<Vec<Tag>>,
    ) -> Vec<(K, Result<DataDone, Error>)> {
        let reads = self
            .jobs
            .iter_mut()
            .flat_map(|e| [&mut e.target, &mut e.source]);
        for read in reads.flatten() {
            if matches!(read, Read::Waits(ticket) if *ticket == reply.ticket) {
                *read = Read::Here(compound(&reply.result));
            }
        }
        self.advance(ctx)
    }

    /// Forgets the changes of the tick that ended.
    pub fn next_tick(&mut self) {
        self.written.clear();
    }

    /// Starts and finishes every job that can, in order.
    fn advance(&mut self, ctx: &mut Ctx) -> Vec<(K, Result<DataDone, Error>)> {
        let mut done = Vec::new();
        let mut at = 0;
        while at < self.jobs.len() {
            let (earlier, rest) = self.jobs.split_at_mut(at);
            let Some(entry) = rest.first_mut() else {
                break;
            };
            if !entry.started && !earlier.iter().any(|e| before(&e.job, &entry.job)) {
                entry.started = true;
                entry.target = fetch(ctx, Some(&entry.job.target));
                entry.source = fetch(ctx, entry.job.source());
            }
            let ready = entry.started
                && !matches!(entry.target, Some(Read::Waits(_)))
                && !matches!(entry.source, Some(Read::Waits(_)));
            if !ready {
                at += 1;
                continue;
            }
            let entry = self.jobs.remove(at);
            let result = self.execute(ctx, &entry.job, entry.target, entry.source);
            done.push((entry.key, result));
        }
        done
    }

    fn execute(
        &mut self,
        ctx: &mut Ctx,
        job: &DataJob,
        target: Option<Read>,
        source: Option<Read>,
    ) -> Result<DataDone, Error> {
        let data = self.data(ctx, &job.target, target)?;
        let source = match job.source() {
            Some(spot) => Some(self.data(ctx, spot, source)?),
            None => None,
        };
        let (done, block) = job.run(ctx, data, source)?;
        if let Some(block) = block {
            if self.written.is_empty() {
                ctx.after(TIMER, 1)?;
            }
            self.written.retain(|w| !w.0.same(&job.target));
            self.written.push((job.target.clone(), block));
        }
        Ok(done)
    }

    /// The data of a spot: what was fetched, or the block as it is now.
    fn data(
        &self,
        ctx: &mut Ctx,
        spot: &DataSpot,
        fetched: Option<Read>,
    ) -> Result<Compound, Error> {
        match (spot, fetched) {
            (_, Some(Read::Here(data))) => data,
            (DataSpot::Block(world, at), _) => match self.written.iter().find(|w| w.0.same(spot)) {
                Some((_, data)) => Ok(data.clone()),
                None => read_block(ctx, *world, *at),
            },
            _ => Err(Error::new("The data was not read")),
        }
    }
}

/// Whether `job` has to wait for `earlier`: it touches what `earlier` changes, or it changes
/// a block that `earlier` still has to read.
fn before(earlier: &DataJob, job: &DataJob) -> bool {
    let touches = |of: &DataJob, spot: &DataSpot| {
        of.target.same(spot) || of.source().is_some_and(|s| s.same(spot))
    };
    (earlier.writes() && touches(job, &earlier.target))
        || (job.writes()
            && matches!(job.target, DataSpot::Block(..))
            && touches(earlier, &job.target))
}

/// Asks for the data of an entity or a storage; a block is read when the job runs.
fn fetch(ctx: &mut Ctx, spot: Option<&DataSpot>) -> Option<Read> {
    let target = spot?.target()?;
    Some(match ctx.fetch_data(target, "") {
        Ok(ticket) => Read::Waits(ticket),
        Err(why) => Read::Here(Err(why)),
    })
}

/// The one compound that the read of a whole target answers.
fn compound(answer: &Result<Vec<Tag>, Error>) -> Result<Compound, Error> {
    match answer.clone()?.pop() {
        Some(Tag::Compound(data)) => Ok(data),
        _ => Err(Error::new("The data was not read")),
    }
}
