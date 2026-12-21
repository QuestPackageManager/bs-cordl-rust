use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorTransitionInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorTransitionInfo", feature = "UnityEngine+AnimatorTransitionInfo")]
    struct AnimatorTransitionInfo {
        fields {
            pub m_FullPath: i32,
            pub m_UserName: i32,
            pub m_Name: i32,
            pub m_HasFixedDuration: bool,
            pub m_Duration: f32,
            pub m_NormalizedTime: f32,
            pub m_AnyState: bool,
            pub m_TransitionType: i32,
        }
    }
}
