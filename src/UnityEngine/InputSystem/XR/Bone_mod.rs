use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Bone")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "Bone", feature = "UnityEngine+InputSystem+XR+Bone")]
    struct Bone {
        fields {
            pub m_ParentBoneIndex: u32,
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Rotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn get_parentBoneIndex() -> u32;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn set_parentBoneIndex(value: u32);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
        }
    }
}
