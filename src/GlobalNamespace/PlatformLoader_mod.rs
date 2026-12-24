use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformLoader")]
cordl_type! {
    #[il2cpp("", "PlatformLoader", feature = "PlatformLoader")]
    class PlatformLoader: crate::BGLib::AppFlow::Initialization::AsyncLoader, marker = UnityObject {
        fields {
            pub _appIdentification: __il::Gc<crate::GlobalNamespace::AppIdentificationSO>,
            pub _mainSettingsAsyncLoader: __il::Gc<crate::GlobalNamespace::MainSettingsAsyncLoader>,
            pub _achievementIdsModel: __il::Gc<crate::GlobalNamespace::AchievementIdsModelSO>,
            pub _mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>,
            pub _graphQLClientProviderInstaller: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _isPlatformPersisted: bool,
            pub _loggingCategory: __il::Gc<__il::Il2CppString>,
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        }
        methods {
            static fn FindOrCreateAnalyticsManager() -> __il::Gc<crate::OSCE::Analytics::AnalyticsManager>;
            inst fn GetPlatformInitParams() -> __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>;
            static fn InitializeAnalyticsEventsDispatcherAsync(telemetry: __il::Gc<crate::Analytics::Model::TelemetryModel>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeMockedPlatformAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializePlatformAsync(useMock: bool, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(5) fn LoadInternalAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_synchronizationStep() -> crate::BGLib::AppFlow::Initialization::AsyncLoader_SynchronizationStep;
        }
    }
}
