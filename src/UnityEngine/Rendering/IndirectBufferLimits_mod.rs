use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectBufferLimits")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectBufferLimits", feature = "UnityEngine+Rendering+IndirectBufferLimits")]
    struct IndirectBufferLimits {
        fields {
            pub maxInstanceCount: i32,
            pub maxDrawCount: i32,
        }
    }
}
