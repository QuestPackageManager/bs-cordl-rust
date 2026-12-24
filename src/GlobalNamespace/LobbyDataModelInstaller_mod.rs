use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyDataModelInstaller")]
cordl_type! {
    #[il2cpp("", "LobbyDataModelInstaller", feature = "LobbyDataModelInstaller")]
    class LobbyDataModelInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
