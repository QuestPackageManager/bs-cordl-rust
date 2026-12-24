use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntroTutorialController")]
cordl_type! {
    #[il2cpp("", "IntroTutorialController", feature = "IntroTutorialController")]
    class IntroTutorialController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _redRing: __il::Gc<crate::GlobalNamespace::IntroTutorialRing>,
            pub _blueRing: __il::Gc<crate::GlobalNamespace::IntroTutorialRing>,
            pub _redRingWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _blueRingWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _textCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _shockWavePS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _finishForParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>,
            pub _bloomFogAnimator: __il::Gc<crate::GlobalNamespace::BloomFogParamsAnimator>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub introTutorialDidFinishEvent: __il::Gc<crate::System::Action>,
            pub _showingFinishAnimation: bool,
            pub _redRingWrapperActive: bool,
            pub _blueRingWrapperActive: bool,
        }
        methods {
            inst fn CleanUp();
            inst fn HandleGameDidPause();
            inst fn HandleGameDidResume();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetFinishAnimationParams(progress: f32);
            inst fn ShowFinishAnimation();
            inst fn ShowFinishAnimationCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_introTutorialDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_introTutorialDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
