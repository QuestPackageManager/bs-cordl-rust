use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HiddenAreaMesh_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HiddenAreaMesh_t", feature = "OVR+OpenVR+HiddenAreaMesh_t")]
    struct HiddenAreaMesh_t {
        fields {
            pub pVertexData: crate::System::IntPtr,
            pub unTriangleCount: u32,
        }
    }
}
