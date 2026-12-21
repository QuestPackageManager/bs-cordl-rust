use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+RenderModel_TextureMap_t_Packed")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "RenderModel_TextureMap_t_Packed", feature = "OVR+OpenVR+RenderModel_TextureMap_t_Packed")]
    struct RenderModel_TextureMap_t_Packed, packed = 4 {
        fields {
            pub unWidth: u16,
            pub unHeight: u16,
            pub rubTextureMapData: crate::System::IntPtr,
        }
        methods {
            inst fn Unpack(unpacked: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_TextureMap_t>);
            inst fn _ctor(unpacked: crate::OVR::OpenVR::RenderModel_TextureMap_t) = ".ctor";
        }
    }
}
