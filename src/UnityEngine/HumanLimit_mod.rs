use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HumanLimit")]
cordl_type! {
    #[il2cpp("UnityEngine", "HumanLimit", feature = "UnityEngine+HumanLimit")]
    struct HumanLimit {
        fields {
            pub m_Min: crate::UnityEngine::Vector3,
            pub m_Max: crate::UnityEngine::Vector3,
            pub m_Center: crate::UnityEngine::Vector3,
            pub m_AxisLength: f32,
            pub m_UseDefaultValues: i32,
        }
    }
}
