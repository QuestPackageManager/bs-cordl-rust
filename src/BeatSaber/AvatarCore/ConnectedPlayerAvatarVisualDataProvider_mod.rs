use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+ConnectedPlayerAvatarVisualDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "ConnectedPlayerAvatarVisualDataProvider", feature = "BeatSaber+AvatarCore+ConnectedPlayerAvatarVisualDataProvider")]
    class ConnectedPlayerAvatarVisualDataProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarVisualDataProvider,
        }
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            ctor fn New(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn _ctor(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>) = ".ctor";
            inst fn get_avatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
        }
    }
}
