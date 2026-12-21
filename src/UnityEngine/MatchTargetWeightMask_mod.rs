use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MatchTargetWeightMask")]
cordl_type! {
    #[il2cpp("UnityEngine", "MatchTargetWeightMask", feature = "UnityEngine+MatchTargetWeightMask")]
    struct MatchTargetWeightMask {
        fields {
            pub m_PositionXYZWeight: crate::UnityEngine::Vector3,
            pub m_RotationWeight: f32,
        }
    }
}
