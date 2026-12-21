use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSessionInitializer")]
cordl_type! {
    #[il2cpp("", "MultiplayerSessionInitializer", feature = "MultiplayerSessionInitializer")]
    struct MultiplayerSessionInitializer {
        implements {
            crate::GlobalNamespace::IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _multiplayerSessionType: crate::GlobalNamespace::MultiplayerSessionType,
        }
        methods {
            inst fn InitializeLocalPlayerSessionState();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, multiplayerSessionType: crate::GlobalNamespace::MultiplayerSessionType) = ".ctor";
        }
    }
}
