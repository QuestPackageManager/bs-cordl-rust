use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManager")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "AsyncReadManager", feature = "Unity+IO+LowLevel+Unsafe+AsyncReadManager")]
    class AsyncReadManager: __il::Il2CppObject {
        methods {
            static fn CloseFileAsync(fileHandle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>, dependency: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn CloseFileAsync_Injected(fileHandle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>, dependency: __il::ByRef<crate::Unity::Jobs::JobHandle>, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            static fn GetFileInfo(filename: __il::Gc<__il::Il2CppString>, result: __il::Gc<__il::Il2CppObject>) -> crate::Unity::IO::LowLevel::Unsafe::ReadHandle;
            static fn GetFileInfoInternal(filename: __il::Gc<__il::Il2CppString>, cmd: __il::Gc<__il::Il2CppObject>) -> crate::Unity::IO::LowLevel::Unsafe::ReadHandle;
            static fn GetFileInfoInternal_Injected(filename: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, cmd: __il::Gc<__il::Il2CppObject>, ret: __il::ByRefMut<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>);
            static fn OpenFileAsync(fileName: __il::Gc<__il::Il2CppString>) -> crate::Unity::IO::LowLevel::Unsafe::FileHandle;
            static fn OpenFileAsync_Internal(fileName: __il::Gc<__il::Il2CppString>) -> crate::Unity::IO::LowLevel::Unsafe::FileHandle;
            static fn OpenFileAsync_Internal_Injected(fileName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::Unity::IO::LowLevel::Unsafe::FileHandle>);
            static fn Read(fileHandle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>, readCmdArray: crate::Unity::IO::LowLevel::Unsafe::ReadCommandArray) -> crate::Unity::IO::LowLevel::Unsafe::ReadHandle;
            static fn ReadWithHandlesInternal_NativeCopy(fileHandle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>, readCmdArray: __il::Gc<__il::Il2CppObject>) -> crate::Unity::IO::LowLevel::Unsafe::ReadHandle;
            static fn ReadWithHandlesInternal_NativeCopy_Injected(fileHandle: __il::ByRef<crate::Unity::IO::LowLevel::Unsafe::FileHandle>, readCmdArray: __il::Gc<__il::Il2CppObject>, ret: __il::ByRefMut<crate::Unity::IO::LowLevel::Unsafe::ReadHandle>);
        }
    }
}
