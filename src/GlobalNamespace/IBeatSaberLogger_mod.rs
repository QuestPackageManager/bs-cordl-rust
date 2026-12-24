use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatSaberLogger")]
cordl_type! {
    #[il2cpp("", "IBeatSaberLogger", feature = "IBeatSaberLogger")]
    interface IBeatSaberLogger, contract = IBeatSaberLogger_Methods {
        methods {
            virtual(5) fn LogError_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "LogError";
            virtual(4) fn LogError_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogError";
            virtual(6) fn LogException_Exception0(exception: __il::Gc<crate::System::Exception>) = "LogException";
            virtual(7) fn LogException_Il2CppObject1(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<__il::Il2CppObject>) = "LogException";
            virtual(3) fn LogWarning_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "LogWarning";
            virtual(2) fn LogWarning_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogWarning";
            virtual(1) fn Log_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "Log";
            virtual(0) fn Log_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "Log";
        }
    }
}
