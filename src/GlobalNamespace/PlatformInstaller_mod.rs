use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformInstaller")]
cordl_type! {
    #[il2cpp("", "PlatformInstaller", feature = "PlatformInstaller")]
    class PlatformInstaller: crate::Zenject::Installer_2<__il::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>, __il::Gc<crate::GlobalNamespace::PlatformInstaller>> {
        fields {
            pub _arguments: __il::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>,
        }
        types {
            #[cfg(feature = "PlatformInstaller+Arguments")]
            pub Arguments = crate::GlobalNamespace::PlatformInstaller_Arguments;
        }
        methods {
            inst fn BindAdditionalContentModel();
            inst fn BindAnalyticsModel();
            inst fn BindBeatmapDataAssetFileModel();
            inst fn BindMockPlatformAdditionalContentModel();
            virtual(7) fn InstallBindings();
            ctor fn New(arguments: __il::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>);
            inst fn _InstallBindings_b__3_0(featureFlagService: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlagService>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher> = "<InstallBindings>b__3_0";
            inst fn _ctor(arguments: __il::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlatformInstaller+Arguments")]
cordl_type! {
    #[il2cpp("", "PlatformInstaller/Arguments", feature = "PlatformInstaller+Arguments")]
    class PlatformInstaller_Arguments: __il::Il2CppObject {
        fields {
            pub useMock: bool,
            pub analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
            pub platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub isPlatformPersisted: bool,
            pub mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>,
            pub graphAppId: u64,
            pub graphQLClientProviderInstaller: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO>,
        }
        methods {
            ctor fn New(useMock: bool, analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, isPlatformPersisted: bool, mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>, graphAppId: u64, graphQLClientProviderInstaller: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO>);
            inst fn _ctor(useMock: bool, analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>, isPlatformPersisted: bool, mockPlatformAdditionalContentModelInitialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>, graphAppId: u64, graphQLClientProviderInstaller: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO>) = ".ctor";
        }
    }
}
