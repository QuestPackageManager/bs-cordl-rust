use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+ConnectedPlayerAvatarVisualDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "ConnectedPlayerAvatarVisualDataProvider", feature = "BeatSaber+AvatarCore+ConnectedPlayerAvatarVisualDataProvider")]
    class ConnectedPlayerAvatarVisualDataProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IAvatarVisualDataProvider,
            crate::System::IDisposable,
        }
        fields {
            pub visualDataDidChangeEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _isVisualDataResolved: bool,
        }
        methods {
            inst fn Dispose();
            inst fn HandleAvatarDidChange(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            ctor fn New(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn _ctor(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>) = ".ctor";
            inst fn add_visualDataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>);
            inst fn get_avatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            inst fn get_isVisualDataResolved() -> bool;
            inst fn remove_visualDataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::MultiplayerAvatarsData>>);
        }
    }
}
