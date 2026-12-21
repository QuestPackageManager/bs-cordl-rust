use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+ScalableImage")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "ScalableImage", feature = "UnityEngine+UIElements+StyleSheets+ScalableImage")]
    struct ScalableImage {
        fields {
            pub normalImage: __il::Gc<crate::UnityEngine::Texture2D>,
            pub highResolutionImage: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
