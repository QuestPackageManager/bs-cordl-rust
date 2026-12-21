use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+FrameParity")]
cordl_type! {
    #[il2cpp("Tweening", "FrameParity")]
    enum FrameParity: i32 {
        AllFrames = 0i32,
        EvenFrames = 2i32,
        OddFrames = 1i32,
    }
}
