use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlagService")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureFlagService", feature = "BeatSaber+FeatureFlags+FeatureFlagService")]
    class FeatureFlagService: __il::Il2CppObject {
        implements {
            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _graphQlClientProvider: __il::Gc<crate::BeatSaber::GraphQL::IGraphQLClientProvider>,
            pub _features: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlags>,
            pub kLogPrefix: __il::Gc<__il::Il2CppString>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _initializationTimeout: crate::System::TimeSpan,
            pub _state: crate::BeatSaber::FeatureFlags::FeatureFlagService_State,
            pub _remoteFlagsResponse: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>,
            pub _graphQLClient: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>,
        }
        types {
            #[cfg(feature = "BeatSaber+FeatureFlags+FeatureFlagService+State")]
            pub State = crate::BeatSaber::FeatureFlags::FeatureFlagService_State;
        }
        methods {
            inst fn Dispose();
            inst fn GetRemoteFlag(remoteFlag: __il::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration_Remote>) -> crate::System::Nullable_1<bool>;
            inst fn GetRemoteFlagWithDependency(remoteWithDep: __il::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration_RemoteWithDependency>) -> crate::System::Nullable_1<bool>;
            inst fn Initialize();
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::BeatSaber::FeatureFlags::FeatureFlagService_State>>;
            inst fn IsFeatureEnabled(feature: crate::BeatSaber::FeatureFlags::Feature) -> crate::System::Nullable_1<bool>;
            inst fn IsFeatureEnabledAsync(feature: crate::BeatSaber::FeatureFlags::Feature) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New(graphQlClientProvider: __il::Gc<crate::BeatSaber::GraphQL::IGraphQLClientProvider>, features: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlags>, initializationTimeoutSecs: i32);
            inst fn QueryRemoteFlagsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn StartInitialization();
            inst fn WaitForInitialization() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _StartInitialization_b__11_0(task: __il::Gc<crate::System::Threading::Tasks::Task_1<crate::BeatSaber::FeatureFlags::FeatureFlagService_State>>) = "<StartInitialization>b__11_0";
            inst fn _ctor(graphQlClientProvider: __il::Gc<crate::BeatSaber::GraphQL::IGraphQLClientProvider>, features: __il::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlags>, initializationTimeoutSecs: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlagService+State")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureFlagService/State")]
    enum FeatureFlagService_State: i32 {
        Initializing = 0i32,
        Offline = 2i32,
        Ready = 1i32,
    }
}
