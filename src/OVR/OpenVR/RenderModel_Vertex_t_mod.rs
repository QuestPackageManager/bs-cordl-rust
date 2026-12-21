use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+RenderModel_Vertex_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "RenderModel_Vertex_t", feature = "OVR+OpenVR+RenderModel_Vertex_t")]
    struct RenderModel_Vertex_t {
        fields {
            pub vPosition: crate::OVR::OpenVR::HmdVector3_t,
            pub vNormal: crate::OVR::OpenVR::HmdVector3_t,
            pub rfTextureCoord0: f32,
            pub rfTextureCoord1: f32,
        }
    }
}
