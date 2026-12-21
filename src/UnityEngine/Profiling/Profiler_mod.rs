use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Profiling+Profiler")]
cordl_type! {
    #[il2cpp("UnityEngine.Profiling", "Profiler", feature = "UnityEngine+Profiling+Profiler")]
    class Profiler: __il::Il2CppObject {
        methods {
            static fn GetAllocatedMemoryForGraphicsDriver() -> i64;
            static fn GetMonoHeapSizeLong() -> i64;
            static fn GetMonoUsedSizeLong() -> i64;
            static fn GetRuntimeMemorySizeLong(o: __il::Gc<crate::UnityEngine::Object>) -> i64;
            static fn GetRuntimeMemorySizeLong_Injected(o: crate::System::IntPtr) -> i64;
            static fn GetTotalAllocatedMemoryLong() -> i64;
            static fn GetTotalReservedMemoryLong() -> i64;
            static fn GetTotalUnusedReservedMemoryLong() -> i64;
            static fn get_enabled() -> bool;
            static fn set_enableBinaryLog(value: bool);
            static fn set_enabled(value: bool);
            static fn set_logFile(value: __il::Gc<__il::Il2CppString>);
            static fn set_logFile_Injected(value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn set_maxUsedMemory(value: i32);
        }
    }
}
