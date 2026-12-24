use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntroTutorialRing")]
cordl_type! {
    #[il2cpp("", "IntroTutorialRing", feature = "IntroTutorialRing")]
    class IntroTutorialRing: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _progressImages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub _saberType: crate::GlobalNamespace::SaberType,
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _activationDuration: f32,
            pub _ringGLowImages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _highlighted: bool,
            pub _emitNextParticleTimer: f32,
            pub _activationProgress: f32,
            pub _sabersInside: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::SaberType>>,
            pub _sabersInsideAfterOnEnable: bool,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn OnTriggerEnter(other: __il::Gc<crate::UnityEngine::Collider>);
            inst fn OnTriggerExit(other: __il::Gc<crate::UnityEngine::Collider>);
            inst fn OnTriggerStay(other: __il::Gc<crate::UnityEngine::Collider>);
            inst fn SetProgressImagesfillAmount(fillAmount: f32);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_fullyActivated() -> bool;
            inst fn get_saberType() -> crate::GlobalNamespace::SaberType;
            inst fn set_alpha(value: f32);
            inst fn set_saberType(value: crate::GlobalNamespace::SaberType);
        }
    }
}
