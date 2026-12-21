use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+ImageSource")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "ImageSource", feature = "UnityEngine+UIElements+StyleSheets+ImageSource")]
    struct ImageSource {
        fields {
            pub texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub sprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub vectorImage: __il::Gc<crate::UnityEngine::UIElements::VectorImage>,
            pub renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        methods {
            inst fn IsNull() -> bool;
        }
    }
}
