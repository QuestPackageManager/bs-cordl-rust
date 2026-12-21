use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Debug")]
cordl_type! {
    #[il2cpp("UnityEngine", "Debug", feature = "UnityEngine+Debug")]
    class Debug: __il::Il2CppObject {
        methods {
            static fn AssertFormat(condition: bool, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn Break();
            static fn CallOverridenDebugHandler(exception: __il::Gc<crate::System::Exception>, obj: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn DrawLine_Injected(start: __il::ByRef<crate::UnityEngine::Vector3>, end: __il::ByRef<crate::UnityEngine::Vector3>, color: __il::ByRef<crate::UnityEngine::Color>, duration: f32, depthTest: bool);
            static fn DrawLine_Vector3_Vector3_Color0(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color) = "DrawLine";
            static fn DrawLine_f32__cordl_bool1(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color, duration: f32, depthTest: bool) = "DrawLine";
            static fn ExtractStackTraceNoAlloc(buffer: __il::Gc<__il::Il2CppObject>, bufferMax: i32, projectFolder: __il::Gc<__il::Il2CppString>) -> i32;
            static fn ExtractStackTraceNoAlloc_Injected(buffer: __il::Gc<__il::Il2CppObject>, bufferMax: i32, projectFolder: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn IsLoggingEnabled() -> bool;
            static fn LogAssertion(message: __il::Gc<__il::Il2CppObject>);
            static fn LogAssertionFormat(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn LogErrorFormat_Il2CppString_Il2CppArray0(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogErrorFormat";
            static fn LogErrorFormat_Object_Il2CppString_Il2CppArray1(context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogErrorFormat";
            static fn LogError_Il2CppObject0(message: __il::Gc<__il::Il2CppObject>) = "LogError";
            static fn LogError_Object1(message: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::UnityEngine::Object>) = "LogError";
            static fn LogException_Exception0(exception: __il::Gc<crate::System::Exception>) = "LogException";
            static fn LogException_Object1(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<crate::UnityEngine::Object>) = "LogException";
            static fn LogFormat_Il2CppString_Il2CppArray0(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogFormat";
            static fn LogFormat_LogType_LogOption_Object_Il2CppString_Il2CppArray1(logType: crate::UnityEngine::LogType, logOptions: crate::UnityEngine::LogOption, context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogFormat";
            static fn LogWarningFormat_Il2CppString_Il2CppArray0(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogWarningFormat";
            static fn LogWarningFormat_Object_Il2CppString_Il2CppArray1(context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogWarningFormat";
            static fn LogWarning_Il2CppObject0(message: __il::Gc<__il::Il2CppObject>) = "LogWarning";
            static fn LogWarning_Object1(message: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::UnityEngine::Object>) = "LogWarning";
            static fn Log_Il2CppObject0(message: __il::Gc<__il::Il2CppObject>) = "Log";
            static fn Log_Object1(message: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::UnityEngine::Object>) = "Log";
            static fn _cordl_Assert_Il2CppString1(condition: bool, message: __il::Gc<__il::Il2CppString>) = "Assert";
            static fn _cordl_Assert__cordl_bool0(condition: bool) = "Assert";
            static fn get_isDebugBuild() -> bool;
            static fn get_unityLogger() -> __il::Gc<crate::UnityEngine::ILogger>;
        }
    }
}
