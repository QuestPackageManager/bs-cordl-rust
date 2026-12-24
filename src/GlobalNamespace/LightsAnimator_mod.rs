use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightsAnimator")]
cordl_type! {
    #[il2cpp("", "LightsAnimator", feature = "LightsAnimator")]
    class LightsAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _directionalLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DirectionalLight>>>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _tween: __il::Gc<crate::Tweening::ColorTween>,
        }
        methods {
            inst fn AnimateToColor(color: crate::UnityEngine::Color, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn Awake();
            inst fn DisableDirectionalLights(delay: f32);
            inst fn DisableDirectionalLightsCoroutine(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn SetLightsColor(color: crate::UnityEngine::Color);
            inst fn SetLightsWidth(width: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
