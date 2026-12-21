use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorStateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorStateInfo", feature = "UnityEngine+AnimatorStateInfo")]
    struct AnimatorStateInfo {
        fields {
            pub m_Name: i32,
            pub m_Path: i32,
            pub m_FullPath: i32,
            pub m_NormalizedTime: f32,
            pub m_Length: f32,
            pub m_Speed: f32,
            pub m_SpeedMultiplier: f32,
            pub m_Tag: i32,
            pub m_Loop: i32,
        }
        methods {
            inst fn get_normalizedTime() -> f32;
        }
    }
}
