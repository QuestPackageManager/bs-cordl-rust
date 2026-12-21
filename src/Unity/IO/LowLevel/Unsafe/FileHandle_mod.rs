use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+FileHandle")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "FileHandle", feature = "Unity+IO+LowLevel+Unsafe+FileHandle")]
    struct FileHandle {
        fields {
            pub fileCommandPtr: crate::System::IntPtr,
            pub version: i32,
        }
        methods {
            inst fn Close(dependency: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn GetJobHandle_Internal(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>) -> crate::Unity::Jobs::JobHandle;
            static fn GetJobHandle_Internal_Injected(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn IsFileHandleValid(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>) -> bool;
            inst fn IsValid() -> bool;
            inst fn get_JobHandle() -> crate::Unity::Jobs::JobHandle;
        }
    }
}
