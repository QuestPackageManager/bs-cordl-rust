use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+LowLevel+BurstCompilerService")]
cordl_type! {
    #[il2cpp("Unity.Burst.LowLevel", "BurstCompilerService", feature = "Unity+Burst+LowLevel+BurstCompilerService")]
    class BurstCompilerService: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+LowLevel+BurstCompilerService+BurstLogType")]
            pub BurstLogType = crate::Unity::Burst::LowLevel::BurstCompilerService_BurstLogType;
        }
        methods {
            static fn CompileAsyncDelegateMethod(delegateMethod: __il::Gc<__il::Il2CppObject>, compilerOptions: __il::Gc<__il::Il2CppString>) -> i32;
            static fn CompileAsyncDelegateMethod_Injected(delegateMethod: __il::Gc<__il::Il2CppObject>, compilerOptions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn GetAsyncCompiledAsyncDelegateMethod(userID: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn GetCurrentExecutionMode() -> u32;
            static fn GetDisassembly(m: __il::Gc<crate::System::Reflection::MethodInfo>, compilerOptions: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDisassembly_Injected(m: __il::Gc<crate::System::Reflection::MethodInfo>, compilerOptions: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetOrCreateSharedMemory(key: __il::ByRefMut<crate::UnityEngine::Hash128>, size_of: u32, alignment: u32) -> __il::Gc<__il::Il2CppObject>;
            static fn LoadBurstLibrary(fullPathToLibBurstGenerated: __il::Gc<__il::Il2CppString>) -> bool;
            static fn LoadBurstLibrary_Injected(fullPathToLibBurstGenerated: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn Log(userData: __il::Gc<__il::Il2CppObject>, logType: crate::Unity::Burst::LowLevel::BurstCompilerService_BurstLogType, message: __il::Gc<__il::Il2CppObject>, filename: __il::Gc<__il::Il2CppObject>, lineNumber: i32);
            static fn RuntimeLog(userData: __il::Gc<__il::Il2CppObject>, logType: crate::Unity::Burst::LowLevel::BurstCompilerService_BurstLogType, message: __il::Gc<__il::Il2CppObject>, filename: __il::Gc<__il::Il2CppObject>, lineNumber: i32);
            static fn SetCurrentExecutionMode(environment: u32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+LowLevel+BurstCompilerService+BurstLogType")]
cordl_type! {
    #[il2cpp("Unity.Burst.LowLevel", "BurstCompilerService/BurstLogType")]
    enum BurstCompilerService_BurstLogType: i32 {
        Error = 2i32,
        Info = 0i32,
        Warning = 1i32,
    }
}
