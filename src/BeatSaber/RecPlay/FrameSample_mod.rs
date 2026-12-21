use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+FrameSample")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "FrameSample", feature = "BeatSaber+RecPlay+FrameSample")]
    struct FrameSample {
        fields {
            pub previous: i32,
            pub next: i32,
            pub alpha: f32,
        }
    }
}
