use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoFileStorage")]
cordl_type! {
    #[il2cpp("", "NoFileStorage", feature = "NoFileStorage")]
    class NoFileStorage: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IFileStorage,
        }
        methods {
            inst fn DeleteFileAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FileExistsAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn LoadFileAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn SaveFileAsync(fileName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
        }
    }
}
