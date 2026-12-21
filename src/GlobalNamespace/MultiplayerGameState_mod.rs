use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerGameState")]
cordl_type! {
    #[il2cpp("", "MultiplayerGameState")]
    enum MultiplayerGameState: i32 {
        Game = 2i32,
        Lobby = 1i32,
        None = 0i32,
    }
}
