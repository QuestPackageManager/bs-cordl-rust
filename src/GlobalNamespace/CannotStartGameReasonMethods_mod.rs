use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CannotStartGameReasonMethods")]
cordl_type! {
    #[il2cpp("", "CannotStartGameReasonMethods", feature = "CannotStartGameReasonMethods")]
    class CannotStartGameReasonMethods: __il::Il2CppObject {
        consts {
            kAllPlayersNotInLobby: &'static str = "LABEL_CANT_START_GAME_ALL_PLAYERS_NOT_IN_LOBBY";
            kAllPlayersSpectating: &'static str = "LABEL_CANT_START_GAME_ALL_PLAYERS_SPECTATING";
            kDoNotOwnSong: &'static str = "LABEL_CANT_START_GAME_DO_NOT_OWN_SONG";
            kNoSongSelected: &'static str = "LABEL_CANT_START_GAME_NO_SONG_SELECTED";
        }
        methods {
            static fn LocalizedKey(cannotStartGameReason: crate::GlobalNamespace::CannotStartGameReason) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
