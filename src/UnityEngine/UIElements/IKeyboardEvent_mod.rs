use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IKeyboardEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IKeyboardEvent", feature = "UnityEngine+UIElements+IKeyboardEvent")]
    interface IKeyboardEvent, contract = IKeyboardEvent_Methods {
        methods {
            virtual(1) fn get_character() -> __il::Il2CppChar;
            virtual(2) fn get_keyCode() -> crate::UnityEngine::KeyCode;
            virtual(0) fn get_modifiers() -> crate::UnityEngine::EventModifiers;
        }
    }
}
