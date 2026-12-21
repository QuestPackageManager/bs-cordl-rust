use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+RenderModel_TextureMap_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "RenderModel_TextureMap_t", feature = "OVR+OpenVR+RenderModel_TextureMap_t")]
    struct RenderModel_TextureMap_t {
        fields {
            pub unWidth: u16,
            pub unHeight: u16,
            pub rubTextureMapData: crate::System::IntPtr,
        }
    }
}
