use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CannotStartGameReason")]
cordl_type! {
    #[il2cpp("", "CannotStartGameReason")]
    enum CannotStartGameReason: i32 {
        AllPlayersNotInLobby = 4i32,
        AllPlayersSpectating = 2i32,
        DoNotOwnSong = 5i32,
        NoSongSelected = 3i32,
        None = 1i32,
    }
}
