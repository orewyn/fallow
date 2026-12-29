//! The connection of the recorder's player, on the player's own thread.

use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::Duration;

use tokio::time::Instant;

use anyhow::{Result, bail};
use orewyn_testclient::protocol::generated::play::Clientbound;
use orewyn_testclient::protocol::generated::play::clientbound::PlayerPosition;
use orewyn_testclient::protocol::generated::play::serverbound::AcceptTeleportation;
use orewyn_testclient::protocol::generated::types::{BlockFace, ContainerInput};
use orewyn_testclient::protocol::{State, read_varint};
use orewyn_testclient::{ClientError, TestClient};

use super::{Do, NAME};

/// How long the client reads between two looks for something to do.
const READ: Duration = Duration::from_millis(50);

pub(super) async fn client(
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
        let pumped = client.pump_play((Instant::now() + READ).into_std()).await?;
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
