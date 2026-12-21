use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TransformUpdateFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TransformUpdateFlags")]
    enum TransformUpdateFlags: u8 {
        HasLightProbeCombined = 1u8,
        IsPartOfStaticBatch = 2u8,
        None = 0u8,
    }
}
