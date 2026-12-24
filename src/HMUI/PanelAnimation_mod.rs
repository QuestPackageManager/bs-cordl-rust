use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+PanelAnimation")]
cordl_type! {
    #[il2cpp("HMUI", "PanelAnimation", feature = "HMUI+PanelAnimation")]
    class PanelAnimation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn AnimationCoroutine(duration: f32, canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, parentCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, scaleXAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, scaleYAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, alphaAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, parentAlphaAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, finishedCallback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn StartAnimation(canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, parentCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>, duration: f32, scaleXAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, scaleYAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, alphaAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, parentAlphaAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, finishedCallback: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
        }
    }
}
