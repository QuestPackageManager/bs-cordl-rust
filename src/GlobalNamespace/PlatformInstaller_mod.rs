use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformInstaller")]
cordl_type! {
    #[il2cpp("", "PlatformInstaller", feature = "PlatformInstaller")]
    class PlatformInstaller: crate::BGLib::AppFlow::Initialization::AsyncInstaller {
        fields {
            pub _setupData: __il::Gc<crate::GlobalNamespace::AppInitSetupData>,
            pub _appIdentification: __il::Gc<crate::GlobalNamespace::AppIdentificationSO>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::NetworkConfigSO>,
            pub _achievementIdsModel: __il::Gc<crate::GlobalNamespace::AchievementIdsModelSO>,
            pub _mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _loggingCategory: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn InitializeAnalyticsEventsDispatcherAsync(telemetry: __il::Gc<crate::Analytics::Model::TelemetryModel>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(8) fn InstallBindings();
            virtual(9) fn LoadResourcesBeforeInstall(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>);
            virtual(10) fn LoadResourcesBeforeInstallAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
