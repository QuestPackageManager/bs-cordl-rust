use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GfxUpdateBufferRange")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GfxUpdateBufferRange", feature = "UnityEngine+UIElements+UIR+GfxUpdateBufferRange")]
    struct GfxUpdateBufferRange {
        fields {
            pub offsetFromWriteStart: u32,
            pub _cordl_size: u32,
            pub source: crate::System::UIntPtr,
        }
    }
}
