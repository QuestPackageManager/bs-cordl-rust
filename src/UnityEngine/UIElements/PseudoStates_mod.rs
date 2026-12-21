use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PseudoStates")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PseudoStates")]
    enum PseudoStates: i32 {
        Active = 1i32,
        Checked = 8i32,
        Disabled = 32i32,
        Focus = 64i32,
        Hover = 2i32,
        None = 0i32,
        Root = 128i32,
    }
}
