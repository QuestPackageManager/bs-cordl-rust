use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+HighlightState")]
cordl_type! {
    #[il2cpp("TMPro", "HighlightState", feature = "TMPro+HighlightState")]
    struct HighlightState {
        fields {
            pub color: crate::UnityEngine::Color32,
            pub padding: crate::TMPro::TMP_Offset,
        }
        methods {
            inst fn Equals_HighlightState1(other: crate::TMPro::HighlightState) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(color: crate::UnityEngine::Color32, padding: crate::TMPro::TMP_Offset) = ".ctor";
            static fn op_Equality(lhs: crate::TMPro::HighlightState, rhs: crate::TMPro::HighlightState) -> bool;
            static fn op_Inequality(lhs: crate::TMPro::HighlightState, rhs: crate::TMPro::HighlightState) -> bool;
        }
    }
}
