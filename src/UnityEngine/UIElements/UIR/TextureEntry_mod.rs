use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TextureEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TextureEntry", feature = "UnityEngine+UIElements+UIR+TextureEntry")]
    struct TextureEntry {
        fields {
            pub source: __il::Gc<crate::UnityEngine::Texture>,
            pub actual: crate::UnityEngine::UIElements::TextureId,
            pub replaced: bool,
        }
    }
}
