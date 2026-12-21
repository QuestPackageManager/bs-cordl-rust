use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileStorageExtensions")]
cordl_type! {
    #[il2cpp("", "FileStorageExtensions", feature = "FileStorageExtensions")]
    class FileStorageExtensions: __il::Il2CppObject {
        consts {
            kSizeInBytesUntilDeserializeWarning: i32 = 10000i32;
        }
        methods {
            static fn DeleteFile(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference);
            static fn FileExists(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> bool;
            static fn LoadFile(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<__il::Il2CppString>;
            static fn LoadFromJSONFile<T>(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> T;
            static fn LoadFromJSONFileAsync<T>(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            static fn SaveFile(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, fileName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference);
            static fn SaveToJSONFile(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, obj: __il::Gc<__il::Il2CppObject>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference, overrideSerializerSettings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>);
            static fn SaveToJSONFileAsync(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, obj: __il::Gc<__il::Il2CppObject>, fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference, overrideSerializerSettings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
