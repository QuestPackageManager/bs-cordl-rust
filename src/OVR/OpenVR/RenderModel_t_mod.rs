use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+RenderModel_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "RenderModel_t", feature = "OVR+OpenVR+RenderModel_t")]
    struct RenderModel_t {
        fields {
            pub rVertexData: crate::System::IntPtr,
            pub unVertexCount: u32,
            pub rIndexData: crate::System::IntPtr,
            pub unTriangleCount: u32,
            pub diffuseTextureId: i32,
        }
    }
}
