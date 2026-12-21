use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DrawRange")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawRange", feature = "UnityEngine+Rendering+DrawRange")]
    struct DrawRange {
        fields {
            pub key: crate::UnityEngine::Rendering::RangeKey,
            pub drawCount: i32,
            pub drawOffset: i32,
        }
    }
}
