use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Spacing")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Spacing", feature = "UnityEngine+UIElements+Spacing")]
    struct Spacing {
        fields {
            pub left: f32,
            pub top: f32,
            pub right: f32,
            pub bottom: f32,
        }
        methods {
            inst fn _ctor(left: f32, top: f32, right: f32, bottom: f32) = ".ctor";
            inst fn get_horizontal() -> f32;
            inst fn get_vertical() -> f32;
            static fn op_Subtraction(r: crate::UnityEngine::Rect, a: crate::UnityEngine::UIElements::Spacing) -> crate::UnityEngine::Rect;
        }
    }
}
