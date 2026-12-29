//! What to measure.

use std::path::PathBuf;
use std::thread;

use anyhow::{Context, Result, bail, ensure};

use super::FALLOW;
use super::square::{Dimension, Square};

/// A server to time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Server {
    Fallow,
    Vanilla,
    Paper,
    Pumpkin,
}

impl Server {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Fallow => "fallow",
            Self::Vanilla => "vanilla",
            Self::Paper => "paper",
            Self::Pumpkin => "pumpkin",
        }
    }

    fn parse(name: &str) -> Result<Self> {
        [Self::Fallow, Self::Vanilla, Self::Paper, Self::Pumpkin]
            .into_iter()
            .find(|server| server.name() == name)
            .with_context(|| format!("no server {name:?}: fallow, vanilla, paper or pumpkin"))
    }
}

pub(super) struct Options {
    /// The servers, in the order in which they are timed.
    pub(super) servers: Vec<Server>,
    /// The generator of Fallow's world.
    pub(super) generator: String,
    /// Another Orewyn checkout to take the instance from.
    pub(super) orewyn: Option<PathBuf>,
    /// The first seed; the others follow it.
    pub(super) first_seed: u64,
    /// How many seeds, one world each.
    pub(super) seeds: u64,
    /// The side of the square of chunks of each world.
    pub(super) size: u32,
    /// The dimension of each world.
    dimension: Dimension,
    /// The chunk in x and z where the square starts.
    from: u32,
    /// `tick.generation-threads` of the instance; 0 is its default.
    pub(super) threads: u64,
    /// The chunk worker threads of Paper.
    pub(super) java_workers: u64,
    /// Whether Fallow's blocks and biomes are compared with the Java servers'.
    pub(super) parity: bool,
    accept_eula: bool,
}

impl Options {
    pub(super) fn parse(args: &[String]) -> Result<Self> {
        let cores = thread::available_parallelism().map_or(1, |n| n.get() as u64);
        let mut options = Self {
            servers: vec![Server::Fallow],
            generator: FALLOW.to_owned(),
            orewyn: None,
            first_seed: 1,
            seeds: 50,
            size: 32,
            dimension: Dimension::default(),
            from: 0,
            threads: 0,
            java_workers: cores,
            parity: false,
            accept_eula: false,
        };
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--parity" => options.parity = true,
                "--accept-eula" => options.accept_eula = true,
                _ => {
                    let value = args.next();
                    let value = value.with_context(|| format!("{flag} needs a value"))?;
                    options.set(flag, value)?;
                }
            }
        }
        options.check()?;
        Ok(options)
    }

    fn set(&mut self, flag: &str, value: &str) -> Result<()> {
        let number = || {
            value
                .parse::<u64>()
                .with_context(|| format!("{flag} {value}"))
        };
        match flag {
            "--server" => {
                self.servers = value.split(',').map(Server::parse).collect::<Result<_>>()?;
            }
            "--generator" => value.clone_into(&mut self.generator),
            "--orewyn" => self.orewyn = Some(PathBuf::from(value)),
            "--generation-threads" => self.threads = number()?,
            "--java-workers" => self.java_workers = number()?,
            "--first-seed" => self.first_seed = number()?,
            "--seeds" => self.seeds = number()?,
            "--size" => self.size = u32::try_from(number()?)?,
            "--dimension" => self.dimension = Dimension::parse(value)?,
            "--from" => self.from = u32::try_from(number()?)?,
            _ => bail!("unknown option {flag}"),
        }
        Ok(())
    }

    /// The chunks that each world has generated.
    pub(super) fn square(&self) -> Square {
        Square {
            dimension: self.dimension,
            from: self.from,
            size: self.size,
        }
    }

    fn check(&self) -> Result<()> {
        // `pregenerate` names a square by a radius in blocks around a chunk
        // corner, so its side in chunks is even.
        ensure!(
            self.size >= 2 && self.size.is_multiple_of(2),
            "--size is an even number of chunks"
        );
        ensure!(self.seeds > 0, "--seeds is at least 1");
        // Pumpkin's config turns its Nether and End off, and only the overworld was run.
        ensure!(
            self.dimension == Dimension::Overworld || !self.servers.contains(&Server::Pumpkin),
            "pumpkin is compared in the overworld alone"
        );
        let java = |s: &Server| matches!(s, Server::Vanilla | Server::Paper);
        ensure!(
            !self.servers.iter().any(java) || self.accept_eula,
            "the Java servers need the Minecraft EULA (https://aka.ms/MinecraftEULA); \
             pass --accept-eula to accept it"
        );
        ensure!(
            !self.parity || (self.servers.len() > 1 && self.servers.contains(&Server::Fallow)),
            "--parity compares Fallow with other servers: --server fallow,vanilla"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Options, Server};

    fn parse(line: &str) -> Option<Options> {
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        Options::parse(&args).ok()
    }

    #[test]
    fn java_servers_need_the_eula_and_parity_needs_both_sides() {
        let both = parse("--server fallow,paper --parity --accept-eula");
        let servers = both.map(|o| o.servers);
        assert_eq!(servers, Some(vec![Server::Fallow, Server::Paper]));
        assert!(parse("--server paper").is_none());
        assert!(parse("--server fallow,pumpkin --parity").is_some());
        assert!(parse("--parity --accept-eula").is_none());
        assert!(parse("--server paper --parity --accept-eula").is_none());
        assert!(parse("--seeds 5 --size 64").is_some());
        assert!(parse("--size 3").is_none());
        assert!(parse("--dimension nether --from 128").is_some());
        assert!(parse("--dimension sky").is_none());
        assert!(parse("--server fallow,pumpkin --dimension end").is_none());
    }
}
