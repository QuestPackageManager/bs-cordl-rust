use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+GCHandleType")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "GCHandleType")]
    enum GCHandleType: i32 {
        Normal = 2i32,
        Pinned = 3i32,
        Weak = 0i32,
        WeakTrackResurrection = 1i32,
    }
}
