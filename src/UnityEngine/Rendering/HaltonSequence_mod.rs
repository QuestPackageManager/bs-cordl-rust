use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HaltonSequence")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HaltonSequence", feature = "UnityEngine+Rendering+HaltonSequence")]
    class HaltonSequence: __il::Il2CppObject {
        methods {
            static fn Get(index: i32, radix: i32) -> f32;
        }
    }
}
