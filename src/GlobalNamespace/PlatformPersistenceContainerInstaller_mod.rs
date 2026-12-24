use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformPersistenceContainerInstaller")]
cordl_type! {
    #[il2cpp("", "PlatformPersistenceContainerInstaller", feature = "PlatformPersistenceContainerInstaller")]
    class PlatformPersistenceContainerInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
