use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacterSpawnAnimationController")]
cordl_type! {
    #[il2cpp("", "BTSCharacterSpawnAnimationController", feature = "BTSCharacterSpawnAnimationController")]
    class BTSCharacterSpawnAnimationController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _spawnCharacterPlayableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _jumpReceiver: __il::Gc<crate::GlobalNamespace::JumpReceiver>,
            pub _appearAnimationEndTime: f32,
            pub _disappearAnimationStartTime: f32,
            pub _rimLightColorSetter: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockColorSetter>,
            pub _rimLightIntensityAnimator: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockFloatAnimator>,
            pub _rimLightEdgeStartAnimator: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockFloatAnimator>,
            pub _songSpeedData: __il::Gc<crate::GlobalNamespace::SongSpeedData>,
            pub animationFinishedEvent: __il::Gc<crate::System::Action>,
            pub _characterActivationTrack: __il::Gc<crate::UnityEngine::Timeline::ActivationTrack>,
            pub _currentBtsCharacter: __il::Gc<crate::GlobalNamespace::BTSCharacter>,
            pub _defaultSpawnCharacterDuration: f32,
            pub _playableDirectorTimeBeforePause: f64,
            pub _animatorNormalizedTimeBeforePause: f32,
        }
        consts {
            kCharacterActivationStreamName: &'static str = "CharacterActivationTrack";
        }
        methods {
            inst fn EndEarlyAnimation();
            inst fn HandleSpawnCharacterPlayableDirectorStopped(playableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn PauseAnimation();
            inst fn PlayAnimation();
            inst fn ResumeAnimation();
            inst fn SetCharacter(btsCharacter: __il::Gc<crate::GlobalNamespace::BTSCharacter>);
            inst fn Start();
            inst fn StopAnimation();
            inst fn WillResumeAnimation();
            inst fn _ctor() = ".ctor";
            inst fn add_animationFinishedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_characterActivationTrack() -> __il::Gc<crate::UnityEngine::Timeline::ActivationTrack>;
            inst fn get_duration() -> f32;
            inst fn get_isCharacterVisible() -> bool;
            inst fn remove_animationFinishedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
