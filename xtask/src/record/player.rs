//! A player of the vanilla server, for the cases that only one can play: the SDK's test
//! client, on a thread that keeps reading, so that the server does not drop it while the
//! game steps.

use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};

use anyhow::{Context, Result, anyhow, bail};
use orewyn_testclient::protocol::generated::play::Clientbound;
use serde_json::{Value, json};

use super::items::Names;
use client::client;
use screen::Screen;

mod client;
mod screen;
pub(super) mod steps;

pub(super) const NAME: &str = "alice";

enum Do {
    Use([i32; 3], i32),
    Click(i32, i16),
    Type(String),
    Close(i32),
}

pub(super) struct Player {
    send: Option<Sender<Do>>,
    seen: Receiver<Clientbound>,
    thread: Option<JoinHandle<Result<()>>>,
    screen: Screen,
    sequence: i32,
}

impl Player {
    #[allow(
        clippy::disallowed_methods,
        reason = "xtask is no plugin, and the server's console blocks the other thread"
    )]
    pub(super) fn join(address: SocketAddr) -> Result<Self> {
        let (send, orders) = channel();
        let (events, seen) = channel();
        let (joined, ready) = channel();
        let thread = thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            runtime.block_on(client(address, &orders, &events, &joined))
        });
        if ready.recv().is_err() {
            // The thread has ended, and says why.
            let why = thread
                .join()
                .map_err(|_| anyhow!("the player's thread broke"))?;
            why?;
            bail!("the player could not join");
        }
        Ok(Self {
            send: Some(send),
            seen,
            thread: Some(thread),
            screen: Screen::default(),
            sequence: 0,
        })
    }

    /// Does one step of a case. `false` when it is not a step of a player.
    pub(super) fn act(&mut self, step: &Value, at: impl Fn() -> Result<[i32; 3]>) -> Result<bool> {
        self.read();
        let window = || self.screen.open.context("no screen is open");
        let order = match step["do"].as_str() {
            Some("interact") => {
                self.sequence += 1;
                Do::Use(at()?, self.sequence)
            }
            Some("click") => Do::Click(window()?, slot(step)?),
            Some("type") => Do::Type(step["text"].as_str().context("no text")?.to_owned()),
            Some("close") => Do::Close(window()?),
            _ => return Ok(false),
        };
        if let Do::Close(_) = order {
            self.screen.open = None;
            self.screen.slots = None;
            self.screen.data.clear();
        }
        let send = self.send.as_ref().context("the player left")?;
        if send.send(order).is_err() {
            return Err(self.why());
        }
        Ok(true)
    }

    /// Why the player's thread ended.
    fn why(&mut self) -> anyhow::Error {
        match self.thread.take().map(JoinHandle::join) {
            Some(Ok(Err(why))) => why,
            _ => anyhow!("the player left"),
        }
    }

    /// What the player sees now, and the items that appeared since the last look.
    pub(super) fn look(&mut self, names: &Names) -> Result<Value> {
        self.read();
        let mut look = json!({ "level": self.screen.level });
        if let Some(slots) = &self.screen.slots {
            let slots = slots.iter().map(|(slot, &(item, count, damage))| {
                Ok(json!([slot, names.get(item)?, count, damage]))
            });
            look["screen"] = slots.collect::<Result<Vec<_>>>()?.into();
            look["data"] = json!(self.screen.data.iter().collect::<Vec<_>>());
        }
        let drops = std::mem::take(&mut self.screen.drops);
        let mut drops: Vec<(&str, i32)> = drops
            .into_values()
            .map(|(item, count)| Ok((names.get(item)?, count)))
            .collect::<Result<_>>()?;
        drops.sort_unstable();
        look["drops"] = json!(drops);
        Ok(look)
    }

    fn read(&mut self) {
        while let Ok(packet) = self.seen.try_recv() {
            self.screen.take(&packet);
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // Ends the loop of the client.
        self.send = None;
        if let Some(thread) = self.thread.take() {
            // The case's own error matters more than what the client met on leaving.
            let _left = thread.join();
        }
    }
}

fn slot(step: &Value) -> Result<i16> {
    let slot = step["slot"].as_i64().context("no slot")?;
    Ok(i16::try_from(slot)?)
}
