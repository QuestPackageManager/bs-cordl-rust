use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GhostDuplicationEffect")]
cordl_type! {
    #[il2cpp("", "GhostDuplicationEffect", feature = "GhostDuplicationEffect")]
    class GhostDuplicationEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _canvases: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
            pub isInitialized: bool,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
        }
        types {
            #[cfg(feature = "GhostDuplicationEffect+GhostEffectParams")]
            pub GhostEffectParams = crate::GlobalNamespace::GhostDuplicationEffect_GhostEffectParams;
        }
        methods {
            inst fn Animate(ghostEffectParams: crate::GlobalNamespace::GhostDuplicationEffect_GhostEffectParams);
            inst fn Awake();
            inst fn HideRedundantWithDelay(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Init();
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn SetDistances(distance: f32, direction: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            inst fn get_alpha() -> f32;
            inst fn get_size() -> f32;
            inst fn set_alpha(value: f32);
            inst fn set_hide(value: bool);
            inst fn set_size(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_GhostDuplicationEffect+GhostEffectParams")]
cordl_type! {
    #[il2cpp("", "GhostDuplicationEffect/GhostEffectParams", feature = "GhostDuplicationEffect+GhostEffectParams")]
    struct GhostDuplicationEffect_GhostEffectParams {
        fields {
            pub startAlpha: f32,
            pub startPosition: crate::UnityEngine::Vector3,
            pub startSize: f32,
            pub endAlpha: f32,
            pub endPosition: crate::UnityEngine::Vector3,
            pub endSize: f32,
            pub duration: f32,
            pub delay: f32,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub distanceCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub peakDistance: f32,
            pub lastPhase: bool,
        }
    }
}
