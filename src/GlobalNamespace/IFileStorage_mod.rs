use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IFileStorage")]
cordl_type! {
    #[il2cpp("", "IFileStorage", feature = "IFileStorage")]
    interface IFileStorage, contract = IFileStorage_Methods {
        methods {
            virtual(2) fn DeleteFileAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(3) fn FileExistsAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(1) fn LoadFileAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(0) fn SaveFileAsync(fileName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
