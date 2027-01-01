//! The single attempt module behind the seven wire legs.
//!
//! Every per-frame wire leg (channel login, room join, song select,
//! shop buy, music buy, gift claim) runs its send/drain
//! through [`OnlineSession::with_drain_timeout`], and the whole set
//! moves as one unit via [`OnlineSession::poll_attempts`]. The rules
//! that keep a silent gateway from freezing the frame loop live here
//! as code, not as comments:
//!
//! * **Timeout-restore**: a short drain window is set before the
//!   section and the resting session timeout is restored afterwards;
//!   a rejected prologue skips the section, a failed restore is traced.
//! * **Retry**: a leg that fails to send keeps its attempt staged so
//!   the next paint retries the *same* leg, never an earlier one.
//! * **Poll order**: the pending-wire drains run before the
//!   lobby/waiting drains, and while an attempt is in flight the
//!   lobby/waiting drains pause outright.

use super::*;
use std::time::Duration;

impl OnlineSession {
    /// Run all wire legs in their pinned order. Call sites use
    /// this seam instead of naming the individual polls.
    /// Current gateway read timeout (for guards).
    #[allow(dead_code)]
    pub(crate) fn gateway_read_timeout(&self) -> Option<Duration> {
        self.gateway.read_timeout().ok().flatten()
    }

    pub(crate) fn poll_attempts(&mut self) {
        self.poll_channel_reconnect();
        self.flush_shop_buy();
        self.poll_shop_buy();
        self.flush_music_buy();
        self.poll_music_buy();
        self.flush_equip();
        self.poll_equip();
        self.flush_myroom_sends();
        self.poll_myroom_replies();
        self.flush_gift_claim();
        self.poll_gift_claim();
        self.poll_channel_login();
        self.poll_room_join();
        self.flush_create_room();
        self.flush_change_room_info();
        self.flush_check_name();
        self.flush_join();
        self.flush_select_music_send();
        self.flush_music_send();
        self.poll_song_select();
    }

    /// Redial the endpoint staged by a mode press, repeat the boot login
    /// on that socket, then refetch the channel list there.
    ///
    /// The exe's mode handler (file `0x74630`, `FUN_00474630`) records the
    /// code offset, clears the list words and calls its reconnect helper
    /// (file `0x18c6c0`, `FUN_0058c6c0`). The helper writes the selected
    /// host and port into the connection descriptor before running its
    /// authorize/login sequence and marks the session reconnected. Its
    /// caller tests the helper result for a relay notice, but the helper
    /// returns success on every path in 7.55, so that sheet is dead
    /// (`docs/parity/channel.md`; REA `ev_2afc26795383b68a3597d6de08663f95ea6245510c43a983aa6fdb3bb3098e28`).
    /// We therefore warn and keep the endpoint staged on failure: no
    /// invented dialog and no quiet return to the old host.
    pub(crate) fn poll_channel_reconnect(&mut self) {
        let Some(target) = self.game.channel_reconnect() else {
            return;
        };
        let mut redial = match GatewayConnection::connect((target.host, target.port)) {
            Ok(gateway) => gateway,
            Err(source) => {
                self.note_channel_redial_outcome("dial-refused");
                tracing::warn!(
                    ?source,
                    host = target.host,
                    port = target.port,
                    "channel reconnect dial failed; endpoint stays staged"
                );
                return;
            }
        };
        if let Err(source) = redial.set_timeouts(Some(SESSION_IO_TIMEOUT)) {
            self.note_channel_redial_outcome("timeout-rejected");
            tracing::warn!(?source, "channel reconnect dial rejected the boot timeout");
            return;
        }
        let Some(login) = self.boot_login.clone() else {
            self.note_channel_redial_outcome("no-boot-login");
            tracing::warn!("channel reconnect has no boot login; endpoint stays staged");
            return;
        };
        if let Err(source) = login.authorize(&mut redial) {
            self.note_channel_redial_outcome("authorize-failed");
            tracing::warn!(
                ?source,
                host = target.host,
                port = target.port,
                "channel reconnect login failed; endpoint stays staged"
            );
            return;
        }
        self.gateway = redial;
        let mut exchange = None;
        self.with_drain_timeout(PENDING_DRAIN_TIMEOUT, "channel reconnect", |session| {
            exchange = Some(session.gateway.exchange(
                Request::GetChannelList.id(),
                &[],
                ChannelList::COMMAND,
            ));
        });
        match exchange {
            Some(Ok(frame)) => match ChannelList::decode_frame(&frame) {
                Ok(list) => {
                    self.note_channel_redial_outcome("list-answered");
                    self.game.take_channel_reconnect();
                    self.game.set_channels(list.channels);
                }
                Err(source) => {
                    self.note_channel_redial_outcome("list-decode-failed");
                    tracing::warn!(?source, "channel reconnect list decode failed");
                }
            },
            Some(Err(source)) => {
                self.note_channel_redial_outcome("list-io-failed");
                tracing::warn!(
                    ?source,
                    host = target.host,
                    port = target.port,
                    "channel reconnect refetch failed after redial"
                );
            }
            None => self.note_channel_redial_outcome("drain-skipped"),
        }
    }

    /// Run one drain section under a short IO timeout and restore the
    /// resting session timeout afterwards — the timeout-restore rule
    /// every per-frame section shares. A rejected prologue traces and
    /// skips the section; a failed restore traces (the next section's
    /// prologue retries the resting set).
    pub(crate) fn with_drain_timeout(
        &mut self,
        short: Duration,
        name: &str,
        section: impl FnOnce(&mut Self),
    ) {
        if let Err(source) = self.gateway.set_timeouts(Some(short)) {
            tracing::debug!(%source, "{name} section skipped: timeout rejected");
            return;
        }
        section(self);
        if let Err(source) = self.gateway.set_timeouts(Some(SESSION_IO_TIMEOUT)) {
            tracing::debug!(%source, "{name} timeout restore failed");
        }
    }
}
