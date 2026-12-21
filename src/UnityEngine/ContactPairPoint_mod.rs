use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContactPairPoint")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContactPairPoint", feature = "UnityEngine+ContactPairPoint")]
    struct ContactPairPoint {
        fields {
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Separation: f32,
            pub m_Normal: crate::UnityEngine::Vector3,
            pub m_InternalFaceIndex0: u32,
            pub m_Impulse: crate::UnityEngine::Vector3,
            pub m_InternalFaceIndex1: u32,
        }
        methods {
            inst fn get_Impulse() -> crate::UnityEngine::Vector3;
            inst fn get_Normal() -> crate::UnityEngine::Vector3;
            inst fn get_Position() -> crate::UnityEngine::Vector3;
            inst fn get_Separation() -> f32;
            inst fn get_impulse() -> crate::UnityEngine::Vector3;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_separation() -> f32;
        }
    }
}
