use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GraphicsFenceType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GraphicsFenceType")]
    enum GraphicsFenceType: i32 {
        AsyncQueueSynchronisation = 0i32,
        CPUSynchronisation = 1i32,
    }
}
