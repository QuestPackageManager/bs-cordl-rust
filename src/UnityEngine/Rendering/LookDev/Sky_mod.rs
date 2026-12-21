use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LookDev+Sky")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.LookDev", "Sky", feature = "UnityEngine+Rendering+LookDev+Sky")]
    struct Sky {
        fields {
            pub cubemap: __il::Gc<crate::UnityEngine::Cubemap>,
            pub longitudeOffset: f32,
            pub exposure: f32,
        }
    }
}
