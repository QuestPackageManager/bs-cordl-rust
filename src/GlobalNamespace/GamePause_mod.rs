use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GamePause")]
cordl_type! {
    #[il2cpp("", "GamePause", feature = "GamePause")]
    class GamePause: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IGamePause,
        }
        fields {
            pub didPauseEvent: __il::Gc<crate::System::Action>,
            pub willResumeEvent: __il::Gc<crate::System::Action>,
            pub didResumeEvent: __il::Gc<crate::System::Action>,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::GameEnergyCounter>,
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _beatmapObjectExecutionRatingsRecorder: __il::Gc<crate::GlobalNamespace::BeatmapObjectExecutionRatingsRecorder>,
            pub _songController: __il::Gc<crate::GlobalNamespace::SongController>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _audioListenerController: __il::Gc<crate::GlobalNamespace::AudioListenerController>,
            pub _pause: bool,
        }
        methods {
            ctor fn New();
            inst fn Pause();
            inst fn Resume();
            inst fn WillResume();
            inst fn _ctor() = ".ctor";
            inst fn add_didPauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_willResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isPaused() -> bool;
            inst fn remove_didPauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_willResumeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
