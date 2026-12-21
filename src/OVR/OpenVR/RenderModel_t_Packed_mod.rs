use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+RenderModel_t_Packed")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "RenderModel_t_Packed", feature = "OVR+OpenVR+RenderModel_t_Packed")]
    struct RenderModel_t_Packed, packed = 4 {
        fields {
            pub rVertexData: crate::System::IntPtr,
            pub unVertexCount: u32,
            pub rIndexData: crate::System::IntPtr,
            pub unTriangleCount: u32,
            pub diffuseTextureId: i32,
        }
        methods {
            inst fn Unpack(unpacked: __il::ByRefMut<crate::OVR::OpenVR::RenderModel_t>);
            inst fn _ctor(unpacked: crate::OVR::OpenVR::RenderModel_t) = ".ctor";
        }
    }
}
