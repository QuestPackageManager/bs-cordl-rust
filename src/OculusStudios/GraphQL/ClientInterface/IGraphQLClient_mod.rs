use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IGraphQLClient")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IGraphQLClient", feature = "OculusStudios+GraphQL+ClientInterface+IGraphQLClient")]
    interface IGraphQLClient {
        methods {
            virtual(0) fn Initialize(endpoint: __il::Gc<__il::Il2CppString>, accessToken: __il::Gc<__il::Il2CppString>, customAppHeaders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, logger: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>);
            virtual(5) fn Mutate_IMutationRequest0(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::EmptyResponseObject>>> = "Mutate";
            virtual(6) fn Mutate_IMutationRequest1<TDomainModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TDomainModel>> = "Mutate";
            virtual(7) fn Mutate_IMutationRequest2<TDomainModel, TViewModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TViewModel>> = "Mutate";
            virtual(12) fn OnApplicationResumed();
            virtual(11) fn OnApplicationSuspended();
            virtual(9) fn PauseRequestQueue();
            virtual(2) fn Query_IQueryRequest0(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::EmptyResponseObject>>> = "Query";
            virtual(3) fn Query_IQueryRequest1<TDomainModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TDomainModel>> = "Query";
            virtual(4) fn Query_IQueryRequest2<TDomainModel, TViewModel>(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TViewModel>> = "Query";
            virtual(8) fn ResetRequestForUserInitiatedRetryAsync(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(10) fn ResumeRequestQueue();
            virtual(14) fn SetApplicationOffline();
            virtual(13) fn SetApplicationOnline();
            virtual(1) fn Update(deltaTime: f32);
        }
    }
}
