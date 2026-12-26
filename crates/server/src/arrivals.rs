//! The users who join a world under way (`specs/noyau/serveur-sur-le-monde-de-depart.md`,
//! section 8): one task compares the list of the users with the world at each region tick, lets
//! in those the world does not know yet, and keeps the invitations up to date.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::advance::period_ms;
use crate::connection::Server;
use crate::logging::{Category, Level, Logs};
use crate::starting;
use crate::users::{self, Seat};

impl Server {
    /// The users of `seats` no character of the world is controlled by.
    fn absent(&self, seats: &[Seat]) -> Vec<Seat> {
        let Some(world) = self.world() else {
            return Vec::new();
        };
        let port = world.port.lock().expect("world lock");
        seats
            .iter()
            .filter(|seat| port.controlled_character(&seat.account).is_none())
            .cloned()
            .collect()
    }

    /// Lets in the devices invited for `seats`, under the names of these users.
    pub fn recognise(&self, seats: &[Seat]) {
        self.invite(users::invited_keys(seats));
        if let Some(world) = self.world() {
            let accounts = seats.iter().map(|seat| seat.account.clone()).collect();
            let mut port = world.port.lock().expect("world lock");
            port.name_characters_after(accounts);
        }
    }

    /// Lets `user` enter the world at the tick reached, with what the starting world under the
    /// repository root `data` would have given it. `Ok(false)`: the tick is closed, the next one
    /// will do.
    pub fn welcome(&self, data: &Path, user: &Seat) -> Result<bool, String> {
        let Some(world) = self.world() else {
            return Err("world.unavailable".to_owned());
        };
        // Long, so outside the lock: the world goes on meanwhile.
        let objects = starting::objects_with(data, user)?;
        let mut port = world.port.lock().expect("world lock");
        let tick = world.reached.load(Ordering::SeqCst);
        let entered = port.welcome(tick, &user.account, &objects)?;
        if entered {
            world.persist(&**port, None)?;
        }
        Ok(entered)
    }
}

/// The task of the arrivals: the list of the users is in the run folder `state`. A user who
/// cannot enter is reported once and does not stop the server.
pub async fn run(
    server: Arc<Server>,
    data: PathBuf,
    state: PathBuf,
    logs: Logs,
) -> Result<(), String> {
    let Some(time) = server.world_time() else {
        return std::future::pending().await;
    };
    let period = Duration::from_millis(period_ms(time));
    let mut known: Option<Vec<Seat>> = None;
    let mut refused: Vec<Seat> = Vec::new();
    loop {
        // A list being repaired by hand keeps the last one read.
        if let Ok(seats) = users::planned(&state)
            && known.as_ref() != Some(&seats)
        {
            server.recognise(&seats);
            known = Some(seats);
        }
        for user in server.absent(known.as_deref().unwrap_or_default()) {
            if refused.contains(&user) {
                continue;
            }
            let entered = tokio::task::spawn_blocking({
                let (server, data, user) = (Arc::clone(&server), data.clone(), user.clone());
                move || server.welcome(&data, &user)
            })
            .await
            .map_err(|e| e.to_string())?;
            match entered {
                Ok(true) => logs.write(
                    Category::World,
                    Level::Info,
                    format_args!("Un nouveau joueur entre dans la partie"),
                ),
                Ok(false) => {}
                Err(reason) => {
                    logs.write(
                        Category::World,
                        Level::Error,
                        format_args!("Un nouveau joueur ne peut pas entrer ({reason})"),
                    );
                    refused.push(user);
                }
            }
        }
        tokio::time::sleep(period).await;
    }
}
