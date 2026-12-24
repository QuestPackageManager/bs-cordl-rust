use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBigAvatarInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerBigAvatarInstaller", feature = "MultiplayerBigAvatarInstaller")]
    class MultiplayerBigAvatarInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _saberManagerInitData: __il::Gc<crate::GlobalNamespace::SaberManager_InitData>,
            pub _playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
