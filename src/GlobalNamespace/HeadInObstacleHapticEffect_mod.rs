use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HeadInObstacleHapticEffect")]
cordl_type! {
    #[il2cpp("", "HeadInObstacleHapticEffect", feature = "HeadInObstacleHapticEffect")]
    class HeadInObstacleHapticEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _headHapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>,
            pub _minimalHapticDuration: f32,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _gameplayLevelSceneTransitionEvents: __il::Gc<crate::GlobalNamespace::GameplayLevelSceneTransitionEvents>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _isGamePaused: bool,
            pub _isLevelFinished: bool,
            pub _minimumTimeUntilHapticEnd: f32,
            pub _wasHeadInWallLastFrame: bool,
        }
        consts {
            kInvalidTime: f32 = -1f32;
        }
        methods {
            inst fn HandleAnyGameplayLevelDidFinish();
            inst fn HandleDidPauseEvent();
            inst fn HandleDidResumeEvent();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
