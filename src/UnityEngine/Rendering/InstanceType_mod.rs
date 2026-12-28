use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceType")]
    enum InstanceType: i32 {
        LODGroup = 0i32,
        SpeedTree = 1i32,
        Count = 2i32,
        ;
        MeshRenderer = LODGroup,
    }
}
