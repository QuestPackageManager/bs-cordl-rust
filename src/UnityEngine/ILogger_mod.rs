use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ILogger")]
cordl_type! {
    #[il2cpp("UnityEngine", "ILogger", feature = "UnityEngine+ILogger")]
    interface ILogger, contract = ILogger_Methods {
        implements {
            crate::UnityEngine::ILogHandler,
        }
        methods {
            virtual(2) fn IsLogTypeAllowed(logType: crate::UnityEngine::LogType) -> bool;
            virtual(5) fn LogError(tag: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn LogFormat(logType: crate::UnityEngine::LogType, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            virtual(3) fn Log_LogType_Il2CppObject0(logType: crate::UnityEngine::LogType, message: __il::Gc<__il::Il2CppObject>) = "Log";
            virtual(4) fn Log_Object1(logType: crate::UnityEngine::LogType, message: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::UnityEngine::Object>) = "Log";
            virtual(1) fn get_logEnabled() -> bool;
            virtual(0) fn get_logHandler() -> __il::Gc<crate::UnityEngine::ILogHandler>;
        }
    }
}
