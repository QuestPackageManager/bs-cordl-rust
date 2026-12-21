use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BackgroundPropertyHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BackgroundPropertyHelper", feature = "UnityEngine+UIElements+BackgroundPropertyHelper")]
    class BackgroundPropertyHelper: __il::Il2CppObject {
        methods {
            static fn ConvertScaleModeToBackgroundPosition(scaleMode: crate::UnityEngine::ScaleMode) -> crate::UnityEngine::UIElements::BackgroundPosition;
            static fn ConvertScaleModeToBackgroundRepeat(scaleMode: crate::UnityEngine::ScaleMode) -> crate::UnityEngine::UIElements::BackgroundRepeat;
            static fn ConvertScaleModeToBackgroundSize(scaleMode: crate::UnityEngine::ScaleMode) -> crate::UnityEngine::UIElements::BackgroundSize;
            static fn ResolveUnityBackgroundScaleMode(backgroundPositionX: crate::UnityEngine::UIElements::BackgroundPosition, backgroundPositionY: crate::UnityEngine::UIElements::BackgroundPosition, backgroundRepeat: crate::UnityEngine::UIElements::BackgroundRepeat, backgroundSize: crate::UnityEngine::UIElements::BackgroundSize, valid: __il::ByRefMut<bool>) -> crate::UnityEngine::ScaleMode;
        }
    }
}
