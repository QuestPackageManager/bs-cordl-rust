use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXSpawnerLoopState")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXSpawnerLoopState")]
    enum VFXSpawnerLoopState: i32 {
        DelayingAfterLoop = 3i32,
        DelayingBeforeLoop = 1i32,
        Finished = 0i32,
        Looping = 2i32,
    }
}
