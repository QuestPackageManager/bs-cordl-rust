use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerIntroCountdown")]
cordl_type! {
    #[il2cpp("", "MultiplayerIntroCountdown", feature = "MultiplayerIntroCountdown")]
    class MultiplayerIntroCountdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _textAppearDuration: f32,
            pub _textDisappearDuration: f32,
            pub _goDisappearDuration: f32,
            pub _partsDistance: f32,
            pub _startLocalPosition: crate::UnityEngine::Vector3,
            pub _targetLocalPosition: crate::UnityEngine::Vector3,
            pub _readyClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _setClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _goClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _buildUpClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _textController0: __il::Gc<crate::GlobalNamespace::MultiplayerIntroCountdownTextController>,
            pub _textController1: __il::Gc<crate::GlobalNamespace::MultiplayerIntroCountdownTextController>,
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _multiplayerOffsetByLocalPlayerPosition: __il::Gc<crate::GlobalNamespace::MultiplayerOffsetPositionByLocalPlayerPosition>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _currentTextController: __il::Gc<crate::GlobalNamespace::MultiplayerIntroCountdownTextController>,
            pub _fontSize: f32,
            pub _alpha: f32,
        }
        consts {
            kCountdownGoLocalizationKey: &'static str = "COUNTDOWN_GO";
            kCountdownReadyLocalizationKey: &'static str = "COUNTDOWN_READY";
            kCountdownSetLocalizationKey: &'static str = "COUNTDOWN_SET";
        }
        methods {
            inst fn Awake();
            inst fn CountdownRoutine(seconds: f32, delay: f32, durationMultiplier: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn PhaseRoutine(text: __il::Gc<__il::Il2CppString>, appearDuration: f32, disappearDuration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn PlayDelayed(audioClip: __il::Gc<crate::UnityEngine::AudioClip>, delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StartCountdown(seconds: f32, delay: f32, durationMultiplier: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_textAppearDuration() -> f32;
        }
    }
}
