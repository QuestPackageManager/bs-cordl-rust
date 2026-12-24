use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyInstaller", feature = "MultiplayerLobbyInstaller")]
    class MultiplayerLobbyInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _multiplayerLobbyAvatarControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarController>,
            pub _multiplayerAvatarPlacePrefab: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarPlace>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
