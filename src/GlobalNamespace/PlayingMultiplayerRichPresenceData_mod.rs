use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayingMultiplayerRichPresenceData")]
cordl_type! {
    #[il2cpp("", "PlayingMultiplayerRichPresenceData", feature = "PlayingMultiplayerRichPresenceData")]
    class PlayingMultiplayerRichPresenceData: crate::GlobalNamespace::InMultiplayerRichPresenceData {
        consts {
            kPlayingMultiplayerLobbyRichPresenceLocalizationKey: &'static str = "PLAYING_MULTIPLAYER_PRESENCE";
        }
        methods {
            ctor fn New(atMaxPartySize: bool);
            inst fn _ctor(atMaxPartySize: bool) = ".ctor";
        }
    }
}
