use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CloseExState")]
cordl_type! {
    #[il2cpp("System.Net", "CloseExState")]
    enum CloseExState: i32 {
        Abort = 1i32,
        Normal = 0i32,
        Silent = 2i32,
    }
}
