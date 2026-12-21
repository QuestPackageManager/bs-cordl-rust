use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppInitSetupInstaller")]
cordl_type! {
    #[il2cpp("", "AppInitSetupInstaller", feature = "AppInitSetupInstaller")]
    class AppInitSetupInstaller: crate::Zenject::MonoInstaller {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
