use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+GraphQLDummyClientProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "GraphQLDummyClientProvider", feature = "BeatSaber+GraphQL+GraphQLDummyClientProvider")]
    class GraphQLDummyClientProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::GraphQL::IGraphQLClientProvider,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub initializationDidFinishEvent: __il::Gc<crate::System::Action>,
            pub globalRequestSucceededEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub globalRequestFailureEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub _graphQLClient: __il::Gc<crate::BeatSaber::GraphQL::DummyGraphQLClient>,
        }
        methods {
            inst fn BeatSaber_GraphQL_IGraphQLClientProvider_InitializeAsync(ctx: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "BeatSaber.GraphQL.IGraphQLClientProvider.InitializeAsync";
            inst fn HandleRequestFailed(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn HandleRequestSucceeded(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            ctor fn New();
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn Zenject_IInitializable_Initialize() = "Zenject.IInitializable.Initialize";
            inst fn _ctor() = ".ctor";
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
