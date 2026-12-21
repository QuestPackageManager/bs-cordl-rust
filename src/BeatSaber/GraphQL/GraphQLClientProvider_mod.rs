use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+GraphQLClientProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "GraphQLClientProvider", feature = "BeatSaber+GraphQL+GraphQLClientProvider")]
    class GraphQLClientProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::GraphQL::IGraphQLClientProvider,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
            crate::Zenject::ITickable,
        }
        fields {
            pub _settings: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientProvider_Settings>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>,
            pub initializationDidFinishEvent: __il::Gc<crate::System::Action>,
            pub globalRequestSucceededEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub globalRequestFailureEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub _graphQLClientEvents: __il::Gc<crate::BeatSaber::GraphQL::GraphQLClientEvents>,
            pub _initializationCancellationToken: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _initializationState_k__BackingField: crate::BeatSaber::GraphQL::BSClientProviderInitializationState,
            pub _graphQLClient: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _customAppHeaders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _isSubscribedToUserAgentChanges: bool,
        }
        types {
            #[cfg(feature = "BeatSaber+GraphQL+GraphQLClientProvider+Settings")]
            pub Settings = crate::BeatSaber::GraphQL::GraphQLClientProvider_Settings;
        }
        methods {
            inst fn Dispose();
            inst fn HandleMetaApiUserAgentValueDidChange();
            inst fn HandleRequestFailed(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn HandleRequestSucceeded(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn InitializationTask(ctx: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Initialize();
            inst fn InitializeAsync(ctx: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn Tick();
            inst fn _Initialize_b__28_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<Initialize>b__28_0";
            inst fn _ctor() = ".ctor";
            inst fn add_globalRequestFailureEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn add_globalRequestSucceededEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn add_initializationDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_graphQLClient() -> __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>;
            inst fn get_initializationState() -> crate::BeatSaber::GraphQL::BSClientProviderInitializationState;
            inst fn remove_globalRequestFailureEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn remove_globalRequestSucceededEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn remove_initializationDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_initializationState(value: crate::BeatSaber::GraphQL::BSClientProviderInitializationState);
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+GraphQLClientProvider+Settings")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "GraphQLClientProvider/Settings", feature = "BeatSaber+GraphQL+GraphQLClientProvider+Settings")]
    class GraphQLClientProvider_Settings: __il::Il2CppObject {
        fields {
            pub endpoint: __il::Gc<__il::Il2CppString>,
            pub autoInitialize: bool,
            pub requestTimeoutMsOverride: i32,
        }
        methods {
            ctor fn New(endpoint: __il::Gc<__il::Il2CppString>, autoInitialize: bool, requestTimeoutMsOverride: i32);
            inst fn _ctor(endpoint: __il::Gc<__il::Il2CppString>, autoInitialize: bool, requestTimeoutMsOverride: i32) = ".ctor";
        }
    }
}
