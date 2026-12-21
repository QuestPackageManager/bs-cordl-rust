use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MarkPositionAdjustment")]
cordl_type! {
    #[il2cpp("TMPro", "MarkPositionAdjustment", feature = "TMPro+MarkPositionAdjustment")]
    struct MarkPositionAdjustment {
        fields {
            pub m_XPositionAdjustment: f32,
            pub m_YPositionAdjustment: f32,
        }
        methods {
            inst fn _ctor(x: f32, y: f32) = ".ctor";
            inst fn get_xPositionAdjustment() -> f32;
            inst fn get_yPositionAdjustment() -> f32;
            inst fn set_xPositionAdjustment(value: f32);
            inst fn set_yPositionAdjustment(value: f32);
        }
    }
}
