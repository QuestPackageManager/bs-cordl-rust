use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RunSongConsoleCommand")]
cordl_type! {
    #[il2cpp("", "RunSongConsoleCommand", feature = "RunSongConsoleCommand")]
    class RunSongConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _songRunningHelper: __il::Gc<crate::GlobalNamespace::SongRunningHelper>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _levelId: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _environment: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _runAutoplay: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _runUnityProfiler: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _difficulty: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<crate::GlobalNamespace::BeatmapDifficulty>>,
            pub _characteristic: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _advancedHud: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _zenMode: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _songSpeed: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<crate::GlobalNamespace::GameplayModifiers_SongSpeed>>,
            pub _blockPause: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _wait: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _recordingRelativePath: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _reportKey: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _startTimeSec: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<f32>>,
            pub _clearNotesOnStart: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _playDurationSec: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<f32>>,
            pub _barrier: __il::Gc<crate::System::Threading::Barrier>,
        }
        consts {
            kSkipSongQueueCommand: &'static str = "skip";
            kStopSongQueueCommand: &'static str = "stop";
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(6) fn Initialize();
            ctor fn New();
            inst fn TryGetLevelCharacteristic(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, characteristic: __il::Gc<__il::Il2CppString>, characteristicEnum: __il::ByRefMut<crate::GlobalNamespace::BeatmapCharacteristic>) -> bool;
            inst fn WaitUntilSongQueueEmpty() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn WaitUntilSongQueueEmptyCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _WaitUntilSongQueueEmptyCoroutine_b__32_0() -> bool = "<WaitUntilSongQueueEmptyCoroutine>b__32_0";
            inst fn _WaitUntilSongQueueEmpty_b__31_0() -> bool = "<WaitUntilSongQueueEmpty>b__31_0";
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
