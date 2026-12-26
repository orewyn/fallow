//! One of several equal parts of the tests, each run on a machine of its own.

use anyhow::{Context, Result, ensure};

/// Part `number` of `count`, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shard {
    number: usize,
    count: usize,
}

impl Shard {
    /// Everything, in one part.
    const WHOLE: Self = Self {
        number: 1,
        count: 1,
    };

    /// The value of `--shard`, or everything without it.
    pub(super) fn from_args(args: &[String]) -> Result<Self> {
        let Some(at) = args.iter().position(|a| a == "--shard") else {
            return Ok(Self::WHOLE);
        };
        let usage = "usage: --shard <number>/<count>, such as 1/2";
        let (number, count) = args
            .get(at + 1)
            .and_then(|value| value.split_once('/'))
            .context(usage)?;
        let shard = Self {
            number: number.parse().context(usage)?,
            count: count.parse().context(usage)?,
        };
        ensure!((1..=shard.count).contains(&shard.number), "{usage}");
        Ok(shard)
    }

    /// Whether the item at `index` is in this part. Each item is in one part.
    pub(super) fn holds(self, index: usize) -> bool {
        index % self.count == self.number - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shard(value: &str) -> Result<Shard> {
        Shard::from_args(&["--shard".to_owned(), value.to_owned()])
    }

    #[test]
    fn every_item_is_in_one_shard() {
        let shards = [
            shard("1/3").unwrap(),
            shard("2/3").unwrap(),
            shard("3/3").unwrap(),
        ];
        for index in 0..10 {
            assert_eq!(shards.iter().filter(|s| s.holds(index)).count(), 1);
        }
        assert!(Shard::from_args(&[]).unwrap().holds(7));
    }

    #[test]
    fn a_shard_outside_the_count_is_refused() {
        for value in ["0/2", "3/2", "1/0", "1", "a/b"] {
            assert!(shard(value).is_err(), "{value}");
        }
    }
}
