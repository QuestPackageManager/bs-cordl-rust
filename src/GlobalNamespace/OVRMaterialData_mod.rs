use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMaterialData")]
cordl_type! {
    #[il2cpp("", "OVRMaterialData", feature = "OVRMaterialData")]
    struct OVRMaterialData {
        fields {
            pub shader: __il::Gc<crate::UnityEngine::Shader>,
            pub textureId: i32,
            pub texture: crate::GlobalNamespace::OVRTextureData,
            pub baseColorFactor: crate::UnityEngine::Color,
        }
    }
}
