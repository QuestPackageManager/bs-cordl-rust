use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FastMemoryFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FastMemoryFlags")]
    enum FastMemoryFlags: i32 {
        None = 0i32,
        SpillBottom = 2i32,
        SpillTop = 1i32,
    }
}
