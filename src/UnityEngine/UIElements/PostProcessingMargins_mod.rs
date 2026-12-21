use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PostProcessingMargins")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PostProcessingMargins", feature = "UnityEngine+UIElements+PostProcessingMargins")]
    struct PostProcessingMargins {
        fields {
            pub m_Left: f32,
            pub m_Top: f32,
            pub m_Right: f32,
            pub m_Bottom: f32,
        }
        methods {
            inst fn get_bottom() -> f32;
            inst fn get_left() -> f32;
            inst fn get_right() -> f32;
            inst fn get_top() -> f32;
            inst fn set_bottom(value: f32);
            inst fn set_left(value: f32);
            inst fn set_right(value: f32);
            inst fn set_top(value: f32);
        }
    }
}
