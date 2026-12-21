use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutSize")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutSize", feature = "UnityEngine+UIElements+Layout+LayoutSize")]
    struct LayoutSize {
        fields {
            pub width: f32,
            pub height: f32,
        }
        methods {
            inst fn _ctor(width: f32, height: f32) = ".ctor";
        }
    }
}
