use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+LobbyAvatarInstaller")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "LobbyAvatarInstaller", feature = "BeatSaber+AvatarCore+LobbyAvatarInstaller")]
    class LobbyAvatarInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
