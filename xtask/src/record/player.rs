//! A player of the vanilla server, for the cases that only one can play: the SDK's test
//! client, on a thread that keeps reading, so that the server does not drop it while the
//! game steps.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use orewyn_testclient::protocol::generated::play::Clientbound;
use orewyn_testclient::protocol::generated::play::clientbound::PlayerPosition;
use orewyn_testclient::protocol::generated::play::serverbound::AcceptTeleportation;
use orewyn_testclient::protocol::generated::types::{
    BlockFace, ContainerInput, DataComponent, EntityDataValue, ItemStack,
};
use orewyn_testclient::protocol::{State, read_varint};
use orewyn_testclient::{ClientError, TestClient};
use serde_json::{Value, json};

use super::items::Names;

pub(super) const NAME: &str = "alice";
/// How long the client reads between two looks for something to do.
const READ: Duration = Duration::from_millis(50);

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

/// What the client shows.
#[derive(Default)]
struct Screen {
    open: Option<i32>,
    /// The item, count and damage of each slot that holds something.
    slots: Option<BTreeMap<usize, (i32, i32, i32)>>,
    data: BTreeMap<i16, i16>,
    level: i32,
    /// The stacks of the item entities that appeared since the last look, by entity.
    drops: BTreeMap<i32, (i32, i32)>,
}

impl Screen {
    fn take(&mut self, packet: &Clientbound) {
        match packet {
            Clientbound::OpenScreen(s) => self.open = Some(s.container_id.0),
            Clientbound::ContainerSetContent(c) if Some(c.container_id.0) == self.open => {
                let slots = c.items.iter().enumerate();
                self.slots = Some(slots.filter_map(|(i, s)| Some((i, stack(s)?))).collect());
            }
            Clientbound::ContainerSetSlot(c) if Some(c.container_id.0) == self.open => {
                if let (Some(slots), Ok(slot)) = (&mut self.slots, usize::try_from(c.slot)) {
                    match stack(&c.item) {
                        Some(held) => slots.insert(slot, held),
                        None => slots.remove(&slot),
                    };
                }
            }
            Clientbound::ContainerSetData(d) if Some(d.container_id.0) == self.open => {
                self.data.insert(d.id, d.value);
            }
            Clientbound::SetExperience(e) => self.level = e.level.0,
            Clientbound::SetEntityData(d) => {
                let held = d.values.items().iter().find_map(|(_, v)| match v {
                    EntityDataValue::ItemStack { value } => stack(value),
                    _ => None,
                });
                if let Some((item, count, _)) = held {
                    self.drops.insert(d.id.0, (item, count));
                }
            }
            _ => {}
        }
    }
}

/// The item, count and damage of a stack.
fn stack(wire: &ItemStack) -> Option<(i32, i32, i32)> {
    let ItemStack::Stack {
        count,
        item,
        components,
    } = wire
    else {
        return None;
    };
    let damage = components.changes.added.iter().find_map(|c| match c {
        DataComponent::Damage { value } => Some(value.0),
        _ => None,
    });
    Some((item.0, count.0, damage.unwrap_or(0)))
}

impl Player {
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

async fn client(
    address: SocketAddr,
    orders: &Receiver<Do>,
    events: &Sender<Clientbound>,
    joined: &Sender<()>,
) -> Result<()> {
    let mut client = TestClient::connect(address).await?;
    client.join_offline(NAME).await?;
    // The frames are read back from the recording: the client's own reading of screens knows
    // the window numbers of orewyn only.
    client.record();
    joined.send(())?;
    loop {
        match orders.try_recv() {
            Ok(order) => obey(&mut client, order).await?,
            Err(TryRecvError::Disconnected) => return Ok(()),
            Err(TryRecvError::Empty) => {}
        }
        let pumped = client.pump_play(Instant::now() + READ).await?;
        if pumped.closed {
            bail!("vanilla disconnected the player: {:?}", pumped.reason);
        }
        for frame in client.take_recording() {
            if frame.state != State::Play {
                continue;
            }
            let mut body = frame.payload.as_slice();
            let id = read_varint(&mut body)?;
            let packet = Clientbound::decode(id, body)?;
            if let Clientbound::PlayerPosition(to) = &packet {
                accept(&mut client, to).await?;
            }
            // The recorder stops to listen when a case ends.
            let _heard = events.send(packet);
        }
    }
}

/// Agrees to a teleport. Until then vanilla ignores what the player does.
async fn accept(client: &mut TestClient, to: &PlayerPosition) -> Result<(), ClientError> {
    let pos = &to.change.position;
    client
        .send_packet(&AcceptTeleportation {
            id: to.id,
            x: pos.x,
            y: pos.y,
            z: pos.z,
            y_rot: to.change.y_rot,
            x_rot: to.change.x_rot,
        })
        .await
}

async fn obey(client: &mut TestClient, order: Do) -> Result<(), ClientError> {
    match order {
        Do::Use(at, sequence) => client.use_item_on(at, BlockFace::Up, sequence).await,
        Do::Click(window, slot) => client.click(window, slot, 0, ContainerInput::Pickup).await,
        Do::Type(text) => client.type_in_menu(&text).await,
        Do::Close(window) => client.close_window(window).await,
    }
}
