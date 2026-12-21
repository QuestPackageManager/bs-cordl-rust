use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+DummyGraphQLClient")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "DummyGraphQLClient", feature = "BeatSaber+GraphQL+DummyGraphQLClient")]
    class DummyGraphQLClient: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient,
        }
        methods {
            inst fn Initialize(endpoint: __il::Gc<__il::Il2CppString>, accessToken: __il::Gc<__il::Il2CppString>, customAppHeaders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, logger: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>);
            ctor fn New();
            inst fn OculusStudios_GraphQL_ClientInterface_IGraphQLClient_Mutate_IMutationRequest0<TDomainModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TDomainModel>> = "OculusStudios.GraphQL.ClientInterface.IGraphQLClient.Mutate";
            inst fn OculusStudios_GraphQL_ClientInterface_IGraphQLClient_Mutate_IMutationRequest1<TDomainModel, TViewModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TViewModel>> = "OculusStudios.GraphQL.ClientInterface.IGraphQLClient.Mutate";
            inst fn OculusStudios_GraphQL_ClientInterface_IGraphQLClient_Query_IQueryRequest0<TDomainModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TDomainModel>> = "OculusStudios.GraphQL.ClientInterface.IGraphQLClient.Query";
            inst fn OculusStudios_GraphQL_ClientInterface_IGraphQLClient_Query_IQueryRequest1<TDomainModel, TViewModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TViewModel>> = "OculusStudios.GraphQL.ClientInterface.IGraphQLClient.Query";
            inst fn OnApplicationResumed();
            inst fn OnApplicationSuspended();
            inst fn PauseRequestQueue();
            inst fn ResetRequestForUserInitiatedRetryAsync(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ResumeRequestQueue();
            inst fn SetApplicationOffline();
            inst fn SetApplicationOnline();
            inst fn Update(deltaTime: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
