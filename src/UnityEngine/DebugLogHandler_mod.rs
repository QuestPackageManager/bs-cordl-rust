use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DebugLogHandler")]
cordl_type! {
    #[il2cpp("UnityEngine", "DebugLogHandler", feature = "UnityEngine+DebugLogHandler")]
    class DebugLogHandler: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ILogHandler,
        }
        methods {
            static fn Internal_Log(level: crate::UnityEngine::LogType, options: crate::UnityEngine::LogOption, msg: __il::Gc<__il::Il2CppString>, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn Internal_LogException(ex: __il::Gc<crate::System::Exception>, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn Internal_LogException_Injected(ex: __il::Gc<crate::System::Exception>, obj: crate::System::IntPtr);
            static fn Internal_Log_Injected(level: crate::UnityEngine::LogType, options: crate::UnityEngine::LogOption, msg: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, obj: crate::System::IntPtr);
            inst fn LogException(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<crate::UnityEngine::Object>);
            inst fn LogFormat_LogOption_Object_Il2CppString_Il2CppArray1(logType: crate::UnityEngine::LogType, logOptions: crate::UnityEngine::LogOption, context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogFormat";
            inst fn LogFormat_Object_Il2CppString_Il2CppArray0(logType: crate::UnityEngine::LogType, context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogFormat";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
