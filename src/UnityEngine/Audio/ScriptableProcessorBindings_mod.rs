use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ScriptableProcessorBindings")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ScriptableProcessorBindings", feature = "UnityEngine+Audio+ScriptableProcessorBindings")]
    class ScriptableProcessorBindings: __il::Il2CppObject {
        methods {
            static fn AddDataToProcessorHandle(control: __il::Gc<__il::Il2CppObject>, handle: __il::ByRef<crate::Unity::Audio::Handle>, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typeHash: i64) -> bool;
            static fn AddDataToProcessorHandleInternal(control: __il::Gc<__il::Il2CppObject>, handle: __il::ByRef<crate::Unity::Audio::Handle>, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typeHash: i64) -> bool;
            static fn CheckProcessorExists(handle: crate::Unity::Audio::Handle, control: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn CheckProcessorExistsInternal(handle: crate::Unity::Audio::Handle, control: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn CheckProcessorExistsInternal_Injected(handle: __il::ByRef<crate::Unity::Audio::Handle>, control: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetAvailableDataForControl(control: __il::Gc<__il::Il2CppObject>, handle: __il::ByRef<crate::Unity::Audio::Handle>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetAvailableDataForRealtime(access: __il::ByRef<crate::UnityEngine::Audio::RealtimeAccess>, handle: __il::ByRef<crate::Unity::Audio::Handle>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetControlDataElementListForProcessorInternal(control: __il::Gc<__il::Il2CppObject>, handle: __il::ByRef<crate::Unity::Audio::Handle>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetRealtimeDataElementListForProcessorInternal(access: __il::Gc<__il::Il2CppObject>, handle: __il::ByRef<crate::Unity::Audio::Handle>) -> __il::Gc<__il::Il2CppObject>;
            static fn IsSystemWideReconfiguring(control: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsSystemWideReconfiguringInternal(control: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn PerformRecursiveConfigure(handle: crate::Unity::Audio::Handle, control: __il::Gc<__il::Il2CppObject>, configuration: __il::ByRef<crate::UnityEngine::AudioConfiguration>);
            static fn PerformRecursiveConfigureInternal(handle: crate::Unity::Audio::Handle, control: __il::Gc<__il::Il2CppObject>, configuration: __il::ByRef<crate::UnityEngine::AudioConfiguration>);
            static fn PerformRecursiveConfigureInternal_Injected(handle: __il::ByRef<crate::Unity::Audio::Handle>, control: __il::Gc<__il::Il2CppObject>, configuration: __il::ByRef<crate::UnityEngine::AudioConfiguration>);
            static fn PerformRecursiveUpdate(handle: crate::Unity::Audio::Handle, control: __il::Gc<__il::Il2CppObject>);
            static fn PerformRecursiveUpdateInternal(handle: crate::Unity::Audio::Handle, control: __il::Gc<__il::Il2CppObject>);
            static fn PerformRecursiveUpdateInternal_Injected(handle: __il::ByRef<crate::Unity::Audio::Handle>, control: __il::Gc<__il::Il2CppObject>);
            static fn QueueProcessorDispose(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>);
            static fn QueueProcessorDisposeInternal(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>);
            static fn ReturnDataFromProcessor(access: __il::ByRef<crate::UnityEngine::Audio::RealtimeAccess>, handle: __il::ByRef<crate::Unity::Audio::Handle>, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typeHash: i64);
            static fn ReturnDataFromProcessorInternal(access: __il::Gc<__il::Il2CppObject>, handle: __il::ByRef<crate::Unity::Audio::Handle>, data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, align: i32, typeHash: i64);
            static fn SendMessageToProcessor(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Audio::ProcessorInstance_Response;
            static fn SendMessageToProcessorInternal(header: __il::Gc<__il::Il2CppObject>, control: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Audio::ProcessorInstance_Response;
            static fn ThrowScriptingExceptionForTest();
            static fn ValidateCanProcess(handle: __il::ByRef<crate::Unity::Audio::Handle>, ctx: __il::ByRef<crate::UnityEngine::Audio::RealtimeContext>);
            static fn ValidateCanProcessInternal(handle: __il::ByRef<crate::Unity::Audio::Handle>, processingContext: __il::Gc<__il::Il2CppObject>);
        }
    }
}
