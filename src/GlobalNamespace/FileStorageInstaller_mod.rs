use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileStorageInstaller")]
cordl_type! {
    #[il2cpp("", "FileStorageInstaller", feature = "FileStorageInstaller")]
    class FileStorageInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
