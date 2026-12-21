use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Directory")]
cordl_type! {
    #[il2cpp("System.IO", "Directory", feature = "System+IO+Directory")]
    class Directory: __il::Il2CppObject {
        methods {
            static fn CreateDirectory(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::DirectoryInfo>;
            static fn Delete(path: __il::Gc<__il::Il2CppString>, recursive: bool);
            static fn EnumerateDirectories_EnumerationOptions1(path: __il::Gc<__il::Il2CppString>, searchPattern: __il::Gc<__il::Il2CppString>, enumerationOptions: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>> = "EnumerateDirectories";
            static fn EnumerateDirectories_SearchOption0(path: __il::Gc<__il::Il2CppString>, searchPattern: __il::Gc<__il::Il2CppString>, searchOption: crate::System::IO::SearchOption) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>> = "EnumerateDirectories";
            static fn EnumerateFileSystemEntries_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>> = "EnumerateFileSystemEntries";
            static fn EnumerateFileSystemEntries_Il2CppString_EnumerationOptions1(path: __il::Gc<__il::Il2CppString>, searchPattern: __il::Gc<__il::Il2CppString>, enumerationOptions: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>> = "EnumerateFileSystemEntries";
            static fn Exists(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetAccessControl_AccessControlSections0(path: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) -> __il::Gc<crate::System::Security::AccessControl::DirectorySecurity> = "GetAccessControl";
            static fn GetAccessControl_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::AccessControl::DirectorySecurity> = "GetAccessControl";
            static fn GetCurrentDirectory() -> __il::Gc<__il::Il2CppString>;
            static fn GetFiles_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetFiles";
            static fn GetFiles_Il2CppString1(path: __il::Gc<__il::Il2CppString>, searchPattern: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetFiles";
            static fn GetFiles_Il2CppString_EnumerationOptions2(path: __il::Gc<__il::Il2CppString>, searchPattern: __il::Gc<__il::Il2CppString>, enumerationOptions: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetFiles";
            static fn GetLogicalDrives() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn InsecureGetCurrentDirectory() -> __il::Gc<__il::Il2CppString>;
            static fn InternalEnumeratePaths(path: __il::Gc<__il::Il2CppString>, searchPattern: __il::Gc<__il::Il2CppString>, searchTarget: crate::System::IO::SearchTarget, options: __il::Gc<crate::System::IO::EnumerationOptions>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn InternalGetDirectoryRoot(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
