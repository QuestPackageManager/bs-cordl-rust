use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongRunningHelper")]
cordl_type! {
    #[il2cpp("", "SongRunningHelper", feature = "SongRunningHelper")]
    class SongRunningHelper: __il::Il2CppObject {
        fields {
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _beatmapLevels: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _playQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::SongRunningHelper_QueuedSongParams>>,
            pub _current: crate::System::Nullable_1<crate::GlobalNamespace::SongRunningHelper_QueuedSongParams>,
            pub _isStopPending: bool,
        }
        types {
            #[cfg(feature = "SongRunningHelper+MessageStrings")]
            pub MessageStrings = crate::GlobalNamespace::SongRunningHelper_MessageStrings;
            #[cfg(feature = "SongRunningHelper+QueuedSongParams")]
            pub QueuedSongParams = crate::GlobalNamespace::SongRunningHelper_QueuedSongParams;
        }
        methods {
            inst fn EnqueueLevel(queuedSongParams: crate::GlobalNamespace::SongRunningHelper_QueuedSongParams) -> bool;
            inst fn FindBeatmapLevelPackBeatmaps(packId: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
            inst fn HandlePauseControllerCanPause(canPause: __il::Gc<crate::System::Action_1<bool>>);
            ctor fn New();
            inst fn StartLevel(queuedSongParams: crate::GlobalNamespace::SongRunningHelper_QueuedSongParams) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StopAllLevels();
            inst fn StopWhenTransitionSettles() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn TrySkipCurrentLevel() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_areSongsRunning() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_SongRunningHelper+MessageStrings")]
cordl_type! {
    #[il2cpp("", "SongRunningHelper/MessageStrings", feature = "SongRunningHelper+MessageStrings")]
    class SongRunningHelper_MessageStrings: __il::Il2CppObject {
        consts {
            kFmtMessagePlayDurationReached: &'static str = "RunSong: -- playDurationSec {0:F1}s reached, stopping level";
            kFmtMessageSongAudioPlaying: &'static str = "RunSong: -- Audio playing (remaining wallclock {0:F1}s)";
            kFmtMessageSongStarted: &'static str = "RunSong: Starting song {0}";
            kFmtMessageSongsRemaining: &'static str = "RunSong: -- There are {0} songs in queue...";
            kLogPrefix: &'static str = "RunSong: ";
            kMessageQueueFinished: &'static str = "RunSong: ---Finished the runsong level queue---";
            kMessageQueueStarted: &'static str = "RunSong: ---Starting the runsong level queue---";
            kMessageSongFinished: &'static str = "RunSong: -- Finished song";
            kMessageSongStarted: &'static str = "RunSong: -- Started song";
        }
    }
}
#[cfg(feature = "cordl_class_SongRunningHelper+QueuedSongParams")]
cordl_type! {
    #[il2cpp("", "SongRunningHelper/QueuedSongParams", feature = "SongRunningHelper+QueuedSongParams")]
    struct SongRunningHelper_QueuedSongParams {
        fields {
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>,
            pub difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub characteristic: crate::GlobalNamespace::BeatmapCharacteristic,
            pub advancedHud: bool,
            pub songSpeed: crate::GlobalNamespace::GameplayModifiers_SongSpeed,
            pub playmodeOptions: crate::GlobalNamespace::PlaymodeOptions,
            pub recordingRelativePath: __il::Gc<__il::Il2CppString>,
            pub profileSong: bool,
            pub reportDescriptor: __il::Gc<__il::Il2CppString>,
            pub songFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>,
            pub zenMode: bool,
            pub disablePause: bool,
            pub startTimeSec: f32,
            pub clearNotesOnStart: bool,
            pub playDurationSec: f32,
        }
        methods {
            inst fn _ctor(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, overrideEnvironmentSettings: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty, advancedHud: bool, songSpeed: crate::GlobalNamespace::GameplayModifiers_SongSpeed, playmodeOptions: crate::GlobalNamespace::PlaymodeOptions, recordingRelativePath: __il::Gc<__il::Il2CppString>, profileSong: bool, reportDescriptor: __il::Gc<__il::Il2CppString>, zenMode: bool, disablePause: bool, songFinishedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, __il::Gc<crate::GlobalNamespace::LevelCompletionResults>>>, startTimeSec: f32, clearNotesOnStart: bool, playDurationSec: f32) = ".ctor";
        }
    }
}
