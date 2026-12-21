use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+MarkPositionAdjustment")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "MarkPositionAdjustment", feature = "UnityEngine+TextCore+LowLevel+MarkPositionAdjustment")]
    struct MarkPositionAdjustment {
        fields {
            pub m_XPositionAdjustment: f32,
            pub m_YPositionAdjustment: f32,
        }
        methods {
            inst fn get_xPositionAdjustment() -> f32;
            inst fn get_yPositionAdjustment() -> f32;
            inst fn set_xPositionAdjustment(value: f32);
            inst fn set_yPositionAdjustment(value: f32);
        }
    }
}
