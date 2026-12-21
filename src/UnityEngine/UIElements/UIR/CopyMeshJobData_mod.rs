use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CopyMeshJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CopyMeshJobData", feature = "UnityEngine+UIElements+UIR+CopyMeshJobData")]
    struct CopyMeshJobData {
        fields {
            pub vertSrc: crate::System::IntPtr,
            pub vertDst: crate::System::IntPtr,
            pub vertCount: i32,
            pub indexSrc: crate::System::IntPtr,
            pub indexDst: crate::System::IntPtr,
            pub indexCount: i32,
            pub indexOffset: i32,
        }
    }
}
