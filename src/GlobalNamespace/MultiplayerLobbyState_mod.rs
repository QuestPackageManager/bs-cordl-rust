use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyState")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyState")]
    enum MultiplayerLobbyState: i32 {
        Error = 5i32,
        GameRunning = 4i32,
        GameStarting = 3i32,
        LobbyCountdown = 2i32,
        LobbySetup = 1i32,
        None = 0i32,
    }
}
