use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileSystem")]
cordl_type! {
    #[il2cpp("System.IO", "FileSystem", feature = "System+IO+FileSystem")]
    class FileSystem: __il::Il2CppObject {
        methods {
            static fn CopyDanglingSymlink(sourceFullPath: __il::Gc<__il::Il2CppString>, destFullPath: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CopyFile(sourceFullPath: __il::Gc<__il::Il2CppString>, destFullPath: __il::Gc<__il::Il2CppString>, overwrite: bool);
            static fn CreateDirectory(fullPath: __il::Gc<__il::Il2CppString>);
            static fn DeleteFile(fullPath: __il::Gc<__il::Il2CppString>);
            static fn DirectoryExists_ByRefMut1(fullPath: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, errorInfo: __il::ByRefMut<crate::GlobalNamespace::Interop_ErrorInfo>) -> bool = "DirectoryExists";
            static fn DirectoryExists_ReadOnlySpan_1_0(fullPath: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool = "DirectoryExists";
            static fn FileExists_ReadOnlySpan_1_0(fullPath: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool = "FileExists";
            static fn FileExists_i32_ByRefMut1(fullPath: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, fileType: i32, errorInfo: __il::ByRefMut<crate::GlobalNamespace::Interop_ErrorInfo>) -> bool = "FileExists";
            static fn GetAttributes(fullPath: __il::Gc<__il::Il2CppString>) -> crate::System::IO::FileAttributes;
            static fn GetLogicalDrives() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn LinkOrCopyFile(sourceFullPath: __il::Gc<__il::Il2CppString>, destFullPath: __il::Gc<__il::Il2CppString>);
            static fn MoveFile(sourceFullPath: __il::Gc<__il::Il2CppString>, destFullPath: __il::Gc<__il::Il2CppString>);
            static fn RemoveDirectory(fullPath: __il::Gc<__il::Il2CppString>, recursive: bool);
            static fn RemoveDirectoryInternal(directory: __il::Gc<crate::System::IO::DirectoryInfo>, recursive: bool, throwOnTopLevelDirectoryNotFound: bool);
            static fn ReplaceFile(sourceFullPath: __il::Gc<__il::Il2CppString>, destFullPath: __il::Gc<__il::Il2CppString>, destBackupFullPath: __il::Gc<__il::Il2CppString>, ignoreMetadataErrors: bool);
            static fn ShouldIgnoreDirectory(name: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
