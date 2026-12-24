use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerMenuInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerMenuInstaller", feature = "MultiplayerMenuInstaller")]
    class MultiplayerMenuInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
