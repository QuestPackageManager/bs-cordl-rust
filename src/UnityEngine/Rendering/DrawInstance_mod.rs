use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DrawInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawInstance", feature = "UnityEngine+Rendering+DrawInstance")]
    struct DrawInstance {
        fields {
            pub key: crate::UnityEngine::Rendering::DrawKey,
            pub instanceIndex: i32,
        }
    }
}
