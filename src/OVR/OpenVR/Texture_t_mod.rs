use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+Texture_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "Texture_t", feature = "OVR+OpenVR+Texture_t")]
    struct Texture_t {
        fields {
            pub handle: crate::System::IntPtr,
            pub eType: crate::OVR::OpenVR::ETextureType,
            pub eColorSpace: crate::OVR::OpenVR::EColorSpace,
        }
    }
}
