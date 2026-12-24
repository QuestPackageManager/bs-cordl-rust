use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerLevelFailController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerLevelFailController", feature = "MultiplayerConnectedPlayerLevelFailController")]
    class MultiplayerConnectedPlayerLevelFailController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _failVFXController: __il::Gc<crate::GlobalNamespace::VFXController>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub playerDidFailEvent: __il::Gc<crate::System::Action>,
            pub _wasActive: bool,
        }
        methods {
            inst fn CheckIfPlayerFailed(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandlePlayerDisconnected(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandlePlayerStateChanged(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_playerDidFailEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_playerDidFailEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
