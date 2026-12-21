use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+MeshGenerationResult")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "MeshGenerationResult", feature = "UnityEngine+XR+MeshGenerationResult")]
    struct MeshGenerationResult {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::MeshGenerationResult>,
        }
        fields {
            pub _MeshId_k__BackingField: crate::UnityEngine::XR::MeshId,
            pub _Mesh_k__BackingField: __il::Gc<crate::UnityEngine::Mesh>,
            pub _MeshCollider_k__BackingField: __il::Gc<crate::UnityEngine::MeshCollider>,
            pub _Status_k__BackingField: crate::UnityEngine::XR::MeshGenerationStatus,
            pub _Attributes_k__BackingField: crate::UnityEngine::XR::MeshVertexAttributes,
            pub _Timestamp_k__BackingField: u64,
            pub _Position_k__BackingField: crate::UnityEngine::Vector3,
            pub _Rotation_k__BackingField: crate::UnityEngine::Quaternion,
            pub _Scale_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_MeshGenerationResult1(other: crate::UnityEngine::XR::MeshGenerationResult) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_Attributes() -> crate::UnityEngine::XR::MeshVertexAttributes;
            inst fn get_Mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_MeshCollider() -> __il::Gc<crate::UnityEngine::MeshCollider>;
            inst fn get_MeshId() -> crate::UnityEngine::XR::MeshId;
            inst fn get_Position() -> crate::UnityEngine::Vector3;
            inst fn get_Rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_Scale() -> crate::UnityEngine::Vector3;
            inst fn get_Status() -> crate::UnityEngine::XR::MeshGenerationStatus;
        }
    }
}
