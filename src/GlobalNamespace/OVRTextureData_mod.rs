use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTextureData")]
cordl_type! {
    #[il2cpp("", "OVRTextureData", feature = "OVRTextureData")]
    struct OVRTextureData {
        fields {
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
            pub width: i32,
            pub height: i32,
            pub format: crate::GlobalNamespace::OVRTextureFormat,
            pub transcodedFormat: crate::UnityEngine::TextureFormat,
            pub uri: __il::Gc<__il::Il2CppString>,
        }
    }
}
