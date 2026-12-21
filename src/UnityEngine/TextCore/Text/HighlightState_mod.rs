use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+HighlightState")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "HighlightState", feature = "UnityEngine+TextCore+Text+HighlightState")]
    struct HighlightState {
        fields {
            pub color: crate::UnityEngine::Color32,
            pub padding: crate::UnityEngine::TextCore::Text::Offset,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(color: crate::UnityEngine::Color32, padding: crate::UnityEngine::TextCore::Text::Offset) = ".ctor";
            static fn op_Equality(lhs: crate::UnityEngine::TextCore::Text::HighlightState, rhs: crate::UnityEngine::TextCore::Text::HighlightState) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::TextCore::Text::HighlightState, rhs: crate::UnityEngine::TextCore::Text::HighlightState) -> bool;
        }
    }
}
