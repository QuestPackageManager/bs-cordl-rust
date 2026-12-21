use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityDebugLogger")]
cordl_type! {
    #[il2cpp("", "UnityDebugLogger", feature = "UnityDebugLogger")]
    class UnityDebugLogger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatSaberLogger,
        }
        methods {
            inst fn LogError_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "LogError";
            inst fn LogError_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogError";
            inst fn LogException_Exception0(exception: __il::Gc<crate::System::Exception>) = "LogException";
            inst fn LogException_Il2CppObject1(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<__il::Il2CppObject>) = "LogException";
            inst fn LogWarning_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "LogWarning";
            inst fn LogWarning_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogWarning";
            inst fn Log_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "Log";
            inst fn Log_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "Log";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
