//! The difficulty the client plays, for native client mods: AppleSkin's estimated-health overlay
//! hides itself in peaceful, where the player heals without food. The read is the client host's
//! because a level handle's `level_difficulty` reads a server level and answers nothing on a
//! client, while vanilla's client keeps the difficulty it was told for the level it shows.
use super::Game;
use horizon_client::command::vanilla::DIFFICULTIES;

impl Game<'_> {
    /// `Level.getDifficulty` for the level the client plays, as `/difficulty` names it:
    /// `peaceful`, `easy`, `normal` or `hard`.
    ///
    /// `ui.difficulty` holds it: the server's `ClientboundChangeDifficultyPacket` sets it on a
    /// remote server, and `load_world_state` restores `level.dat`'s `difficulty_settings` in
    /// single player. None outside a client world.
    pub(super) fn difficulty(&self) -> Option<&'static str> {
        self.native_client_level()?;
        DIFFICULTIES.get(usize::from(self.ui.difficulty)).copied()
    }
}
