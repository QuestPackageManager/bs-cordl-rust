use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeAtlas")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeAtlas", feature = "UnityEngine+UIElements+UIR+RenderTreeAtlas")]
    class RenderTreeAtlas: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeAtlas+AtlasBlock")]
            pub AtlasBlock = crate::UnityEngine::UIElements::UIR::RenderTreeAtlas_AtlasBlock;
        }
        methods {
            static fn CreateTextureForAtlasBlock(block: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::RenderTreeAtlas_AtlasBlock>, forceGammaRendering: bool, allocatedNewTexture: __il::ByRefMut<bool>) -> bool;
            static fn ReserveSize(width: i32, height: i32, block: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::RenderTreeAtlas_AtlasBlock>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeAtlas+AtlasBlock")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeAtlas/AtlasBlock", feature = "UnityEngine+UIElements+UIR+RenderTreeAtlas+AtlasBlock")]
    struct RenderTreeAtlas_AtlasBlock {
        fields {
            pub width: i32,
            pub height: i32,
            pub rect: crate::UnityEngine::RectInt,
            pub uvRect: crate::UnityEngine::Rect,
            pub texture: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        methods {
            inst fn _ctor(w: i32, h: i32, r: crate::UnityEngine::RectInt, uv: crate::UnityEngine::Rect) = ".ctor";
        }
    }
}
