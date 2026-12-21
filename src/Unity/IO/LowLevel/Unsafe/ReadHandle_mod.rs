use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+ReadHandle")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "ReadHandle", feature = "Unity+IO+LowLevel+Unsafe+ReadHandle")]
    struct ReadHandle {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub ptr: crate::System::IntPtr,
            pub version: i32,
        }
        methods {
            inst fn Cancel();
            static fn CancelInternal(handle: crate::Unity::IO::LowLevel::Unsafe::ReadHandle);
            static fn CancelInternal_Injected(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>);
            inst fn Dispose();
            static fn GetJobHandle(handle: crate::Unity::IO::LowLevel::Unsafe::ReadHandle) -> crate::Unity::Jobs::JobHandle;
            static fn GetJobHandle_Injected(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn GetReadStatus(handle: crate::Unity::IO::LowLevel::Unsafe::ReadHandle) -> crate::Unity::IO::LowLevel::Unsafe::ReadStatus;
            static fn GetReadStatus_Injected(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>) -> crate::Unity::IO::LowLevel::Unsafe::ReadStatus;
            static fn IsReadHandleValid(handle: crate::Unity::IO::LowLevel::Unsafe::ReadHandle) -> bool;
            static fn IsReadHandleValid_Injected(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>) -> bool;
            inst fn IsValid() -> bool;
            static fn ReleaseReadHandle(handle: crate::Unity::IO::LowLevel::Unsafe::ReadHandle);
            static fn ReleaseReadHandle_Injected(handle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>);
            inst fn get_JobHandle() -> crate::Unity::Jobs::JobHandle;
            inst fn get_Status() -> crate::Unity::IO::LowLevel::Unsafe::ReadStatus;
        }
    }
}
