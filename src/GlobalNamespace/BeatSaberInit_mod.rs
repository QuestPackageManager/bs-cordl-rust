use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberInit")]
cordl_type! {
    #[il2cpp("", "BeatSaberInit", feature = "BeatSaberInit")]
    class BeatSaberInit: crate::GlobalNamespace::AppInit, marker = UnityObject {
        fields {
            pub _mainSystemInit: __il::Gc<crate::GlobalNamespace::MainSystemInit>,
            pub _questSettingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub _standaloneSettingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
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
            inst fn EvaluateTargetDestination() -> __il::Gc<crate::BeatSaber::Destinations::Destination>;
            virtual(8) fn InstallBindings();
            static fn LogBuildInfoAndRequestQuit();
            ctor fn New();
            virtual(9) fn PreInitializeAsync(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(10) fn RepeatableSetupAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(11) fn TransitionToNextSceneAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
            inst fn get_settingsApplicator() -> __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>;
        }
    }
}
