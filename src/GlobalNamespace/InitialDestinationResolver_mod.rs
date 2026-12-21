use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InitialDestinationResolver")]
cordl_type! {
    #[il2cpp("", "InitialDestinationResolver", feature = "InitialDestinationResolver")]
    class InitialDestinationResolver: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Destinations::IInitialDestinationResolver,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _controller: __il::Gc<crate::BeatSaber::Destinations::InitialDestinationController>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub characteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _playerDataFileModel: __il::Gc<crate::GlobalNamespace::PlayerDataFileModel>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>,
            pub _transitions: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _recordingToolManager: __il::Gc<crate::GlobalNamespace::RecordingToolManager>,
            pub _lastDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>,
        }
        methods {
            static fn DelaySmallAmountOfTime() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToCreditsAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToMainMenuAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToRecordingToolAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToStandardLevelAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToStartupErrorAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToTargetDestinationAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GoToTutorialAsync(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Initialize();
            inst fn InitializeScenesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeStandardLevelSetupData(setupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>);
            inst fn LaunchRecordingToolAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn PresentHealthWarningAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn PresentShaderWarmUpAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _GoToCreditsAsync_g__HandleCreditsSceneDidFinish_24_0(setupData: __il::Gc<crate::GlobalNamespace::CreditsScenesTransitionSetupDataSO>) = "<GoToCreditsAsync>g__HandleCreditsSceneDidFinish|24_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
