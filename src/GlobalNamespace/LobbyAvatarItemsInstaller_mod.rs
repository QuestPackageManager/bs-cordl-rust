use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyAvatarItemsInstaller")]
cordl_type! {
    #[il2cpp("", "LobbyAvatarItemsInstaller", feature = "LobbyAvatarItemsInstaller")]
    class LobbyAvatarItemsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
