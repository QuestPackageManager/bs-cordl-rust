use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GraphicEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GraphicEntry", feature = "UnityEngine+UIElements+UIR+GraphicEntry")]
    struct GraphicEntry {
        fields {
            pub source: __il::Gc<crate::UnityEngine::Texture>,
            pub actual: crate::UnityEngine::UIElements::TextureId,
            pub replaced: bool,
            pub vectorImage: __il::Gc<crate::UnityEngine::UIElements::VectorImage>,
        }
    }
}
