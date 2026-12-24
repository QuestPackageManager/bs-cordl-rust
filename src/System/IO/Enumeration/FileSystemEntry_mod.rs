use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Enumeration+FileSystemEntry")]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEntry", feature = "System+IO+Enumeration+FileSystemEntry")]
    struct FileSystemEntry {
        fields {
            pub _directoryEntry: crate::GlobalNamespace::Interop_Sys_DirectoryEntry,
            pub _status: crate::System::IO::FileStatus,
            pub _pathBuffer: crate::System::Span_1<__il::Il2CppChar>,
            pub _fullPath: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _fileName: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _fileNameBuffer: crate::System::IO::Enumeration::FileSystemEntry___fileNameBuffer_e__FixedBuffer,
            pub _initialAttributes: crate::System::IO::FileAttributes,
            pub _Directory_k__BackingField: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _RootDirectory_k__BackingField: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub _OriginalRootDirectory_k__BackingField: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
        }
        types {
            #[cfg(feature = "System+IO+Enumeration+FileSystemEntry+__fileNameBuffer_e__FixedBuffer")]
            pub __fileNameBuffer_e__FixedBuffer = crate::System::IO::Enumeration::FileSystemEntry___fileNameBuffer_e__FixedBuffer;
        }
        methods {
            static fn Initialize(entry: __il::ByRefMut<crate::System::IO::Enumeration::FileSystemEntry>, directoryEntry: crate::GlobalNamespace::Interop_Sys_DirectoryEntry, directory: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, rootDirectory: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, originalRootDirectory: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, pathBuffer: crate::System::Span_1<__il::Il2CppChar>) -> crate::System::IO::FileAttributes;
            inst fn ToSpecifiedFullPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Attributes() -> crate::System::IO::FileAttributes;
            inst fn get_Directory() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn get_FileName() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn get_FullPath() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn get_IsDirectory() -> bool;
            inst fn get_OriginalRootDirectory() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn get_RootDirectory() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn set_Directory(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn set_OriginalRootDirectory(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn set_RootDirectory(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+IO+Enumeration+FileSystemEntry+__fileNameBuffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("System.IO.Enumeration", "FileSystemEntry/<_fileNameBuffer>e__FixedBuffer", feature = "System+IO+Enumeration+FileSystemEntry+__fileNameBuffer_e__FixedBuffer")]
    struct FileSystemEntry___fileNameBuffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: __il::Il2CppChar,
            __cordl_padding: crate::__cordl::Padding<510, u8>,
        }
    }
}
