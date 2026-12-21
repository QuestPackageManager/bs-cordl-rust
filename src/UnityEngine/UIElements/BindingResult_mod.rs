use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingResult")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingResult", feature = "UnityEngine+UIElements+BindingResult")]
    struct BindingResult {
        fields {
            pub _status_k__BackingField: crate::UnityEngine::UIElements::BindingStatus,
            pub _message_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(status: crate::UnityEngine::UIElements::BindingStatus, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_status() -> crate::UnityEngine::UIElements::BindingStatus;
        }
    }
}
