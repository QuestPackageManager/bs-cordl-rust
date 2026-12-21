use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ListLogger")]
cordl_type! {
    #[il2cpp("", "ListLogger", feature = "ListLogger")]
    class ListLogger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatSaberLogger,
        }
        fields {
            pub _messages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ListLogger_LogMessage>>>,
        }
        types {
            #[cfg(feature = "ListLogger+LogMessage")]
            pub LogMessage = crate::GlobalNamespace::ListLogger_LogMessage;
            #[cfg(feature = "ListLogger+LogType")]
            pub LogType = crate::GlobalNamespace::ListLogger_LogType;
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
            inst fn get_messages() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ListLogger_LogMessage>>>;
        }
    }
}
#[cfg(feature = "cordl_class_ListLogger+LogMessage")]
cordl_type! {
    #[il2cpp("", "ListLogger/LogMessage", feature = "ListLogger+LogMessage")]
    class ListLogger_LogMessage: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::GlobalNamespace::ListLogger_LogType,
            pub message: __il::Gc<__il::Il2CppString>,
            pub context: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(_cordl_type: crate::GlobalNamespace::ListLogger_LogType, message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: crate::GlobalNamespace::ListLogger_LogType, message: __il::Gc<__il::Il2CppString>, context: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ListLogger+LogType")]
cordl_type! {
    #[il2cpp("", "ListLogger/LogType")]
    enum ListLogger_LogType: i32 {
        Error = 2i32,
        Exception = 3i32,
        Info = 0i32,
        Warning = 1i32,
    }
}
