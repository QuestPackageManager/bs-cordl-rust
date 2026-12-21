use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+MockGraphQLClientProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "MockGraphQLClientProvider", feature = "BeatSaber+GraphQL+MockGraphQLClientProvider")]
    class MockGraphQLClientProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::GraphQL::IGraphQLClientProvider,
        }
        fields {
            pub InitializeState: crate::BeatSaber::GraphQL::BSClientProviderInitializationState,
            pub InitializeTaskSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
            pub ThrowOnInitialize: __il::Gc<crate::System::Exception>,
            pub _graphQLClient_k__BackingField: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>,
            pub initializationDidFinishEvent: __il::Gc<crate::System::Action>,
            pub globalRequestSucceededEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub globalRequestFailureEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
        }
        methods {
            inst fn InitializeAsync(ctx: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(graphQLClient: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>);
            inst fn _InitializeAsync_b__18_0(_cordl__: __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>) = "<InitializeAsync>b__18_0";
            inst fn _ctor(graphQLClient: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>) = ".ctor";
            inst fn add_globalRequestFailureEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn add_globalRequestSucceededEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn add_initializationDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_graphQLClient() -> __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>;
            inst fn get_initializationState() -> crate::BeatSaber::GraphQL::BSClientProviderInitializationState;
            inst fn remove_globalRequestFailureEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn remove_globalRequestSucceededEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn remove_initializationDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
