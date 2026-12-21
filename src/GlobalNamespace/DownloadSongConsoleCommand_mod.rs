use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DownloadSongConsoleCommand")]
cordl_type! {
    #[il2cpp("", "DownloadSongConsoleCommand", feature = "DownloadSongConsoleCommand")]
    class DownloadSongConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _downloadError: __il::Gc<__il::Il2CppString>,
            pub _downloadFailed: bool,
            pub _levelId: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            kDownloadTimeoutSeconds: f32 = 300f32;
            kInstalledStatus: &'static str = "installed";
            kPollIntervalSeconds: f32 = 2f32;
        }
        types {
            #[cfg(feature = "DownloadSongConsoleCommand+AssetLookup")]
            pub AssetLookup = crate::GlobalNamespace::DownloadSongConsoleCommand_AssetLookup;
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            static fn FindAssetByBundleNameAsync(assetBundleName: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_3<crate::GlobalNamespace::DownloadSongConsoleCommand_AssetLookup, u64, __il::Gc<__il::Il2CppString>>>>;
            ctor fn New();
            inst fn _ExecuteAsync_b__12_0(message: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>>>) = "<ExecuteAsync>b__12_0";
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_DownloadSongConsoleCommand+AssetLookup")]
cordl_type! {
    #[il2cpp("", "DownloadSongConsoleCommand/AssetLookup")]
    enum DownloadSongConsoleCommand_AssetLookup: i32 {
        Found = 0i32,
        ListError = 2i32,
        NotFound = 1i32,
    }
}
