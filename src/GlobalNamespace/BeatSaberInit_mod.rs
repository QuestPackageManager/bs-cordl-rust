use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberInit")]
cordl_type! {
    #[il2cpp("", "BeatSaberInit", feature = "BeatSaberInit")]
    class BeatSaberInit: crate::GlobalNamespace::AppInit {
        fields {
            pub _mainSystemInit: __il::Gc<crate::GlobalNamespace::MainSystemInit>,
            pub _questSettingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub _standaloneSettingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub _playerDataModel: __il::Gc<crate::Zenject::LazyInject_1<__il::Gc<crate::GlobalNamespace::PlayerDataModel>>>,
            pub _initialDestinationController: __il::Gc<crate::BeatSaber::Destinations::InitialDestinationController>,
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub commandLineArguments: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult,
        }
        consts {
            kInBuildGameVersion: &'static str = "InBuildGameVersion";
            kMissingOpenXRRuntimeErrorSubtitle: &'static str = "LABEL_MISSING_OPEN_XR_RUNTIME_ERROR";
            kMissingOpenXRRuntimeErrorTitle: &'static str = "TITLE_MISSING_OPEN_XR_RUNTIME_ERROR";
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            virtual(9) fn PreloadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(10) fn RepeatableSetupAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(11) fn TransitionToNextSceneAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _TransitionToNextSceneAsync_g__GetDestinationOverride_13_0() -> __il::Gc<crate::BeatSaber::Destinations::Destination> = "<TransitionToNextSceneAsync>g__GetDestinationOverride|13_0";
            inst fn _ctor() = ".ctor";
            inst fn get_settingsApplicator() -> __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>;
        }
    }
}
