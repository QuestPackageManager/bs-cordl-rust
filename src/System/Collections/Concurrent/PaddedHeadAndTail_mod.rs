use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+PaddedHeadAndTail")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "PaddedHeadAndTail", feature = "System+Collections+Concurrent+PaddedHeadAndTail")]
    struct PaddedHeadAndTail, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<384, u32>,
        }
        accessors {
            safe fn Head, set_Head: i32 = 0x80;
            safe fn Tail, set_Tail: i32 = 0x100;
        }
    }
}
