use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeLogger")]
cordl_type! {
    #[il2cpp("", "CompositeLogger", feature = "CompositeLogger")]
    class CompositeLogger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatSaberLogger,
        }
        fields {
            pub _loggers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberLogger>>>,
        }
        methods {
            inst fn AddLogger(logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>);
            inst fn LogError_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "LogError";
            inst fn LogError_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogError";
            inst fn LogException_Exception0(exception: __il::Gc<crate::System::Exception>) = "LogException";
            inst fn LogException_Il2CppObject1(exception: __il::Gc<crate::System::Exception>, context: __il::Gc<__il::Il2CppObject>) = "LogException";
            inst fn LogWarning_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "LogWarning";
            inst fn LogWarning_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogWarning";
            inst fn Log_Il2CppObject1(message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = "Log";
            inst fn Log_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "Log";
            ctor fn New(loggers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberLogger>>>);
            inst fn _ctor(loggers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberLogger>>>) = ".ctor";
        }
    }
}
