use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarDisplayContext")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarDisplayContext")]
    enum AvatarDisplayContext: i32 {
        MultiplayerBigAvatar = 5i32,
        MultiplayerGameplay = 3i32,
        MultiplayerLobby = 2i32,
        MultiplayerResults = 4i32,
        UI = 1i32,
        Unknown = 0i32,
    }
}
