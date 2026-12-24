use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+IGraphQLClientProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "IGraphQLClientProvider", feature = "BeatSaber+GraphQL+IGraphQLClientProvider")]
    interface IGraphQLClientProvider, contract = IGraphQLClientProvider_Methods {
        methods {
            virtual(2) fn InitializeAsync(ctx: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(7) fn add_globalRequestFailureEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            virtual(5) fn add_globalRequestSucceededEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            virtual(3) fn add_initializationDidFinishEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn get_graphQLClient() -> __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient>;
            virtual(0) fn get_initializationState() -> crate::BeatSaber::GraphQL::BSClientProviderInitializationState;
            virtual(8) fn remove_globalRequestFailureEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            virtual(6) fn remove_globalRequestSucceededEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            virtual(4) fn remove_initializationDidFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
