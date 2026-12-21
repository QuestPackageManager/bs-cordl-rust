use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RunSongScreenshotsConsoleCommand")]
cordl_type! {
    #[il2cpp("", "RunSongScreenshotsConsoleCommand", feature = "RunSongScreenshotsConsoleCommand")]
    class RunSongScreenshotsConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _beatmapLevels: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _screenshotLevelStarter: __il::Gc<crate::GlobalNamespace::ScreenshotLevelStarter>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _terminalView: __il::Gc<crate::GlobalNamespace::ITerminalView>,
            pub _songId: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _difficulty: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _characteristic: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _screenshotPeriod: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<f32>>,
            pub _screenshotTimes: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _framerate: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<i32>>,
            pub _wait: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub _barrier: __il::Gc<crate::System::Threading::Barrier>,
        }
        methods {
            inst fn EnqueueScreenshotLevelManually(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(6) fn Initialize();
            ctor fn New();
            inst fn WaitUntilScreenshotQueueEmpty() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn WaitUntilScreenshotQueueEmptyCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn _EnqueueScreenshotLevelManually_g__ParseNumber_19_1(x: __il::Gc<__il::Il2CppString>) -> f32 = "<EnqueueScreenshotLevelManually>g__ParseNumber|19_1";
            inst fn _WaitUntilScreenshotQueueEmptyCoroutine_b__21_0() -> bool = "<WaitUntilScreenshotQueueEmptyCoroutine>b__21_0";
            inst fn _WaitUntilScreenshotQueueEmpty_b__20_0() -> bool = "<WaitUntilScreenshotQueueEmpty>b__20_0";
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
