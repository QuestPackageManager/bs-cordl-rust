use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+State")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "State", feature = "UnityEngine+UIElements+UIR+State")]
    struct State {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub texture: crate::UnityEngine::UIElements::TextureId,
            pub stencilRef: i32,
            pub sdfScale: f32,
            pub sharpness: f32,
        }
    }
}
