use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ILogHandler")]
cordl_type! {
    #[il2cpp("UnityEngine", "ILogHandler", feature = "UnityEngine+ILogHandler")]
    interface ILogHandler, contract = ILogHandler_Methods {
        methods {
            virtual(1) fn LogException(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<crate::UnityEngine::Object>);
            virtual(0) fn LogFormat(logType: crate::UnityEngine::LogType, context: __il::Gc<crate::UnityEngine::Object>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
