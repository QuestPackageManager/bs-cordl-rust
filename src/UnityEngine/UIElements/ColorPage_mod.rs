use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ColorPage")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ColorPage", feature = "UnityEngine+UIElements+ColorPage")]
    struct ColorPage {
        fields {
            pub isValid: bool,
            pub pageAndID: crate::UnityEngine::Color32,
        }
        methods {
            static fn Init(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> crate::UnityEngine::UIElements::ColorPage;
            inst fn ToNativeColorPage() -> crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage;
        }
    }
}
