use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Logger")]
cordl_type! {
    #[il2cpp("UnityEngine", "Logger", feature = "UnityEngine+Logger")]
    class Logger: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ILogHandler,
            crate::UnityEngine::ILogger,
        }
        fields {
            pub _logHandler_k__BackingField: __il::Gc<crate::UnityEngine::ILogHandler>,
            pub _logEnabled_k__BackingField: bool,
            pub _filterLogType_k__BackingField: crate::UnityEngine::LogType,
        }
        methods {
            static fn GetString(message: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn IsLogTypeAllowed(logType: crate::UnityEngine::LogType) -> bool;
            inst fn LogError(tag: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppObject>);
            inst fn LogException(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<crate::UnityEngine::Object>);
            inst fn LogFormat_Il2CppString_Il2CppArray0(logType: crate::UnityEngine::LogType, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogFormat";
            inst fn LogFormat_Object_Il2CppString_Il2CppArray1(logType: crate::UnityEngine::LogType, context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "LogFormat";
            inst fn Log_LogType_Il2CppObject0(logType: crate::UnityEngine::LogType, message: __il::Gc<__il::Il2CppObject>) = "Log";
            inst fn Log_Object1(logType: crate::UnityEngine::LogType, message: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::UnityEngine::Object>) = "Log";
            ctor fn New(logHandler: __il::Gc<crate::UnityEngine::ILogHandler>);
            inst fn _ctor(logHandler: __il::Gc<crate::UnityEngine::ILogHandler>) = ".ctor";
            inst fn get_filterLogType() -> crate::UnityEngine::LogType;
            inst fn get_logEnabled() -> bool;
            inst fn get_logHandler() -> __il::Gc<crate::UnityEngine::ILogHandler>;
            inst fn set_filterLogType(value: crate::UnityEngine::LogType);
            inst fn set_logEnabled(value: bool);
            inst fn set_logHandler(value: __il::Gc<crate::UnityEngine::ILogHandler>);
        }
    }
}
