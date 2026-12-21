use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HumanDescription")]
cordl_type! {
    #[il2cpp("UnityEngine", "HumanDescription", feature = "UnityEngine+HumanDescription")]
    struct HumanDescription {
        fields {
            pub human: __il::Gc<__il::Il2CppArray<crate::UnityEngine::HumanBone>>,
            pub skeleton: __il::Gc<__il::Il2CppArray<crate::UnityEngine::SkeletonBone>>,
            pub m_ArmTwist: f32,
            pub m_ForeArmTwist: f32,
            pub m_UpperLegTwist: f32,
            pub m_LegTwist: f32,
            pub m_ArmStretch: f32,
            pub m_LegStretch: f32,
            pub m_FeetSpacing: f32,
            pub m_GlobalScale: f32,
            pub m_RootMotionBoneName: __il::Gc<__il::Il2CppString>,
            pub m_HasTranslationDoF: bool,
            pub m_HasExtraRoot: bool,
            pub m_SkeletonHasParents: bool,
        }
    }
}
