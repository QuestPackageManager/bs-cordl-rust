use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EHiddenAreaMeshType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EHiddenAreaMeshType")]
    enum EHiddenAreaMeshType: i32 {
        k_eHiddenAreaMesh_Inverse = 1i32,
        k_eHiddenAreaMesh_LineLoop = 2i32,
        k_eHiddenAreaMesh_Max = 3i32,
        k_eHiddenAreaMesh_Standard = 0i32,
    }
}
