use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConsoleMessage")]
cordl_type! {
    #[il2cpp("", "ConsoleMessage", feature = "ConsoleMessage")]
    struct ConsoleMessage {
        fields {
            pub message: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: crate::UnityEngine::LogType,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType) = ".ctor";
        }
    }
}
