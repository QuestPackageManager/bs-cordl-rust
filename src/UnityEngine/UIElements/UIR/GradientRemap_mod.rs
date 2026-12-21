use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GradientRemap")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GradientRemap", feature = "UnityEngine+UIElements+UIR+GradientRemap")]
    class GradientRemap: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::GradientRemap>> {
        fields {
            pub origIndex: i32,
            pub destIndex: i32,
            pub location: crate::UnityEngine::RectInt,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::GradientRemap>,
            pub atlas: crate::UnityEngine::UIElements::TextureId,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
