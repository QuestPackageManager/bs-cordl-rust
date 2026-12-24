use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileStatus")]
cordl_type! {
    #[il2cpp("System.IO", "FileStatus", feature = "System+IO+FileStatus")]
    struct FileStatus {
        fields {
            pub _fileStatus: crate::GlobalNamespace::Interop_Sys_FileStatus,
            pub _fileStatusInitialized: i32,
            pub _InitiallyDirectory_k__BackingField: bool,
            pub _isDirectory: bool,
            pub _exists: bool,
        }
        methods {
            inst fn EnsureStatInitialized(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, continueOnError: bool);
            inst fn GetAttributes(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, fileName: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::IO::FileAttributes;
            inst fn GetExists(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            inst fn GetLastWriteTime(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, continueOnError: bool) -> crate::System::DateTimeOffset;
            inst fn GetLength(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, continueOnError: bool) -> i64;
            static fn Initialize(status: __il::ByRefMut<crate::System::IO::FileStatus>, isDirectory: bool);
            inst fn IsReadOnly(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, continueOnError: bool) -> bool;
            inst fn Refresh(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn UnixTimeToDateTimeOffset(seconds: i64, nanoseconds: i64) -> crate::System::DateTimeOffset;
            inst fn get_InitiallyDirectory() -> bool;
            inst fn set_InitiallyDirectory(value: bool);
        }
    }
}
