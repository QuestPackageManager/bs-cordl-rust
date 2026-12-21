use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+Memory+MemoryProfiler")]
cordl_type! {
    #[il2cpp("Unity.Profiling.Memory", "MemoryProfiler", feature = "Unity+Profiling+Memory+MemoryProfiler")]
    class MemoryProfiler: __il::Il2CppObject {
        methods {
            static fn FinalizeSnapshot(path: __il::Gc<__il::Il2CppString>, result: bool);
            static fn PrepareMetadata() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn SaveScreenshotToDisk(path: __il::Gc<__il::Il2CppString>, result: bool, pixelsPtr: crate::System::IntPtr, pixelsCount: i32, format: crate::UnityEngine::TextureFormat, width: i32, height: i32);
            static fn WriteIntToByteArray(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, value: i32) -> i32;
            static fn WriteStringToByteArray(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, value: __il::Gc<__il::Il2CppString>) -> i32;
        }
    }
}
