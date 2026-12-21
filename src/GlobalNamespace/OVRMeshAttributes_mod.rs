use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMeshAttributes")]
cordl_type! {
    #[il2cpp("", "OVRMeshAttributes", feature = "OVRMeshAttributes")]
    struct OVRMeshAttributes {
        fields {
            pub vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub tangents: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub texcoords: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub boneWeights: __il::Gc<__il::Il2CppArray<crate::UnityEngine::BoneWeight>>,
        }
    }
}
