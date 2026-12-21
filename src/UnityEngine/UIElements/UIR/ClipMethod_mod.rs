use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ClipMethod")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ClipMethod")]
    enum ClipMethod: i32 {
        NotClipped = 1i32,
        Scissor = 2i32,
        ShaderDiscard = 3i32,
        Stencil = 4i32,
        Undetermined = 0i32,
    }
}
