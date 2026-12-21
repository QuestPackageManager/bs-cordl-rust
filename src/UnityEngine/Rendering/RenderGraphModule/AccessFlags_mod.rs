use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+AccessFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "AccessFlags")]
    enum AccessFlags: i32 {
        Discard = 4i32,
        None = 0i32,
        Read = 1i32,
        ReadWrite = 3i32,
        Write = 2i32,
        WriteAll = 6i32,
    }
}
