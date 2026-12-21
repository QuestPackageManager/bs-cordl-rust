use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatSaberConnectedPlayer")]
cordl_type! {
    #[il2cpp("", "IBeatSaberConnectedPlayer", feature = "IBeatSaberConnectedPlayer")]
    interface IBeatSaberConnectedPlayer {
        implements {
            crate::GlobalNamespace::IConnectedPlayer,
        }
        methods {
            virtual(0) fn get_multiplayerAvatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
        }
    }
}
