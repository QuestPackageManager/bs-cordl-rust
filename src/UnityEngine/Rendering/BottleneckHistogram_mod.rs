use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BottleneckHistogram")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BottleneckHistogram", feature = "UnityEngine+Rendering+BottleneckHistogram")]
    struct BottleneckHistogram {
        fields {
            pub PresentLimited: f32,
            pub CPU: f32,
            pub GPU: f32,
            pub Balanced: f32,
        }
    }
}
