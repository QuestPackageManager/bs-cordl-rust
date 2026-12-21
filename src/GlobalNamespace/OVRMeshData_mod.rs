use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMeshData")]
cordl_type! {
    #[il2cpp("", "OVRMeshData", feature = "OVRMeshData")]
    struct OVRMeshData {
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub baseAttributes: crate::GlobalNamespace::OVRMeshAttributes,
            pub morphTargets: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRMeshAttributes>>,
        }
    }
}
