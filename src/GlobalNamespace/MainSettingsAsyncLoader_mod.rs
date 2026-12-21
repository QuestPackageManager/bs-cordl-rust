use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainSettingsAsyncLoader")]
cordl_type! {
    #[il2cpp("", "MainSettingsAsyncLoader", feature = "MainSettingsAsyncLoader")]
    class MainSettingsAsyncLoader: crate::BGLib::AppFlow::Initialization::AsyncInstaller {
        fields {
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::NetworkConfigSO>,
            pub _hapticFeedbackControllerPrefab: __il::Gc<crate::GlobalNamespace::HapticFeedbackManager>,
            pub _audioManagerConfig: __il::Gc<crate::GlobalNamespace::AudioManagerConfigSO>,
            pub _setupData: __il::Gc<crate::GlobalNamespace::AppInitSetupData>,
            pub _commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult,
            pub _settingManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            virtual(8) fn InstallBindings();
            inst fn InstallBindingsThatRelyOnSettings();
            virtual(9) fn LoadResourcesBeforeInstall(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>);
            virtual(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isRunningFromTests() -> bool;
        }
    }
}
