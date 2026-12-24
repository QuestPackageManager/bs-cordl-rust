use crate::__cordl::prelude::*;
// The parent, `crate::GlobalNamespace::BaseStateTransition_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_ColorStateTransition_1")]
cordl_type! {
    #[il2cpp("", "ColorStateTransition`1", feature = "ColorStateTransition_1")]
    class ColorStateTransition_1<T>: crate::GlobalNamespace::BaseStateTransition_1<T>, parent_fields = 0x2c {
        __cordl_parent__component: T,
    }, contract = ColorStateTransition_1_Methods, marker = UnityObject {
        fields {
            pub _transition: __il::Gc<crate::GlobalNamespace::ColorTransitionSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_disabledColor() -> crate::UnityEngine::Color;
            virtual(20) fn get_highlightedColor() -> crate::UnityEngine::Color;
            virtual(19) fn get_normalColor() -> crate::UnityEngine::Color;
            virtual(21) fn get_pressedColor() -> crate::UnityEngine::Color;
            virtual(24) fn get_selectedAndHighlightedColor() -> crate::UnityEngine::Color;
            virtual(23) fn get_selectedColor() -> crate::UnityEngine::Color;
            virtual(4) fn get_transition() -> __il::Gc<crate::GlobalNamespace::BaseTransitionSO>;
        }
    }
}
