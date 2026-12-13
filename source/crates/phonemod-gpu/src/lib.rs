//! What `larp_hle::settings::shop` (shared with larp, crates\larp-hle) reads
//! from larp-gpu, given by the mods-folder DLL instead (apps\phonemod).

pub mod frametimes {
    use std::sync::OnceLock;
    use std::time::Instant;

    static WORLD: OnceLock<Instant> = OnceLock::new();

    /// When the world began, if it has. larp takes the first presented frame
    /// of 1000 draws or more; the DLL sees no draws and takes the moment the
    /// player's character is placed and the game clock runs (apps\phonemod
    /// `world.rs`).
    pub fn world_began_at() -> Option<Instant> {
        WORLD.get().copied()
    }

    pub fn set_world_began() {
        let _ = WORLD.set(Instant::now());
    }

    /// When the title last showed a blank half second (larp counts draws;
    /// the DLL does not see them): never, so the prompts wait their longest
    /// settle after a jump (shophud.rs).
    pub fn last_blank() -> Option<Instant> {
        None
    }
}

/// larp-gpu's phone screen: the DLL's own copy is `phonemod-hle`'s
/// `phonescreen.rs`; a test's flat picture of the screen is not taken.
pub mod phonescreen {
    pub fn request_dump(_name: &str) {}
}
