use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+VectorImageRenderInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "VectorImageRenderInfo", feature = "UnityEngine+UIElements+UIR+VectorImageRenderInfo")]
    class VectorImageRenderInfo: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageRenderInfo>> {
        fields {
            pub useCount: i32,
            pub firstGradientRemap: __il::Gc<crate::UnityEngine::UIElements::UIR::GradientRemap>,
            pub gradientSettingsAlloc: crate::UnityEngine::UIElements::UIR::Alloc,
            pub atlas: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
