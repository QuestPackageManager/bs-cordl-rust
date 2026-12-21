use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileSystemFileStorage")]
cordl_type! {
    #[il2cpp("", "FileSystemFileStorage", feature = "FileSystemFileStorage")]
    class FileSystemFileStorage: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IFileStorage,
        }
        fields {
            pub _persistentDataPath: __il::Gc<__il::Il2CppString>,
            pub _commandQueueMap: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BackgroundCommandQueue>>>,
        }
        types {
            #[cfg(feature = "FileSystemFileStorage+DeleteFileCommand")]
            pub DeleteFileCommand = crate::GlobalNamespace::FileSystemFileStorage_DeleteFileCommand;
            #[cfg(feature = "FileSystemFileStorage+FileExistsCommand")]
            pub FileExistsCommand = crate::GlobalNamespace::FileSystemFileStorage_FileExistsCommand;
            #[cfg(feature = "FileSystemFileStorage+LoadFileCommand")]
            pub LoadFileCommand = crate::GlobalNamespace::FileSystemFileStorage_LoadFileCommand;
            #[cfg(feature = "FileSystemFileStorage+SaveFileCommand")]
            pub SaveFileCommand = crate::GlobalNamespace::FileSystemFileStorage_SaveFileCommand;
        }
        methods {
            inst fn DeleteFileAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn FileExistsAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            static fn GetBackupFilePath(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetCommandQueue(fileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BackgroundCommandQueue>;
            inst fn GetFilePath(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<__il::Il2CppString>;
            static fn GetTempFilePath(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LoadFileAsync(fileName: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn SaveFileAsync(fileName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, storageLocation: crate::GlobalNamespace::StoragePreference) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FileSystemFileStorage+DeleteFileCommand")]
cordl_type! {
    #[il2cpp("", "FileSystemFileStorage/DeleteFileCommand", feature = "FileSystemFileStorage+DeleteFileCommand")]
    class FileSystemFileStorage_DeleteFileCommand: crate::GlobalNamespace::SyncBackgroundCommand {
        fields {
            pub _filePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(5) fn ExecuteInternal();
            ctor fn New(filePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(filePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FileSystemFileStorage+FileExistsCommand")]
cordl_type! {
    #[il2cpp("", "FileSystemFileStorage/FileExistsCommand", feature = "FileSystemFileStorage+FileExistsCommand")]
    class FileSystemFileStorage_FileExistsCommand: crate::GlobalNamespace::SyncBackgroundCommand_1<bool> {
        fields {
            pub _filePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(5) fn ExecuteInternal() -> bool;
            ctor fn New(filePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(filePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FileSystemFileStorage+LoadFileCommand")]
cordl_type! {
    #[il2cpp("", "FileSystemFileStorage/LoadFileCommand", feature = "FileSystemFileStorage+LoadFileCommand")]
    class FileSystemFileStorage_LoadFileCommand: crate::GlobalNamespace::SyncBackgroundCommand_1<__il::Gc<__il::Il2CppString>> {
        fields {
            pub _filePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(5) fn ExecuteInternal() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(filePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(filePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FileSystemFileStorage+SaveFileCommand")]
cordl_type! {
    #[il2cpp("", "FileSystemFileStorage/SaveFileCommand", feature = "FileSystemFileStorage+SaveFileCommand")]
    class FileSystemFileStorage_SaveFileCommand: crate::GlobalNamespace::SyncBackgroundCommand {
        fields {
            pub _filePath: __il::Gc<__il::Il2CppString>,
            pub _value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(5) fn ExecuteInternal();
            ctor fn New(filePath: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(filePath: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
