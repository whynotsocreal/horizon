use super::*;

impl Game<'_> {
    /// The difficulty the client last learned for the level it is playing, as `/difficulty`
    /// names it (`Level.getDifficulty`): `peaceful`, `easy`, `normal` or `hard`.
    ///
    /// Vanilla's client keeps it from the server's `ClientboundChangeDifficultyPacket` on a
    /// remote server and from the world's own setting in single player, which is what
    /// `ui.difficulty` holds. A level handle's `level_difficulty` reads a server level and
    /// answers nothing on a client, so a client-side gate that asks about the difficulty being
    /// played — AppleSkin's estimated-health overlay skips peaceful, where the player heals
    /// without food — reads it here. `None` outside a client world.
    pub(in crate::game) fn local_difficulty(&self) -> Option<&'static str> {
        if !self.native_window() || self.player.is_none() {
            return None;
        }
        horizon_client::command::vanilla::DIFFICULTIES
            .get(usize::from(self.ui.difficulty))
            .copied()
    }
}
