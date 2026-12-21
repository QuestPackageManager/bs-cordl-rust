use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+IPinnable")]
cordl_type! {
    #[il2cpp("System.Buffers", "IPinnable", feature = "System+Buffers+IPinnable")]
    interface IPinnable {
        methods {
            virtual(0) fn Unpin();
        }
    }
}
