use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileSystemHelper")]
cordl_type! {
    #[il2cpp("", "FileSystemHelper", feature = "FileSystemHelper")]
    class FileSystemHelper: __il::Il2CppObject {
        methods {
            static fn FindFirstExistedParentPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn HasWritePermission(accessControlList: __il::Gc<crate::System::Security::AccessControl::FileSystemSecurity>) -> bool;
            static fn HasWritePermissionOnDirectory(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn HasWritePermissionOnFile(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsFileWritable(path: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
