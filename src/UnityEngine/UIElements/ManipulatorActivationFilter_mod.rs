use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ManipulatorActivationFilter")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ManipulatorActivationFilter", feature = "UnityEngine+UIElements+ManipulatorActivationFilter")]
    struct ManipulatorActivationFilter {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::ManipulatorActivationFilter>,
        }
        fields {
            pub _button_k__BackingField: crate::UnityEngine::UIElements::MouseButton,
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
            pub _clickCount_k__BackingField: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ManipulatorActivationFilter1(other: crate::UnityEngine::UIElements::ManipulatorActivationFilter) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn HasModifiers(e: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
            inst fn MatchModifiers(alt: bool, ctrl: bool, shift: bool, command: bool) -> bool;
            inst fn Matches(e: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
            inst fn get_button() -> crate::UnityEngine::UIElements::MouseButton;
            inst fn get_clickCount() -> i32;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn set_button(value: crate::UnityEngine::UIElements::MouseButton);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
        }
    }
}
