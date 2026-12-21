use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+BeatLeaderboardsState")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "BeatLeaderboardsState")]
    enum BeatLeaderboardsState: i32 {
        Disabled = 1i32,
        ErroredOrUninitialized = 0i32,
        Ready = 2i32,
    }
}
