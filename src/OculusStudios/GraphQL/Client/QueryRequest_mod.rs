use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+QueryRequest")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "QueryRequest", feature = "OculusStudios+GraphQL+Client+QueryRequest")]
    class QueryRequest: crate::OculusStudios::GraphQL::ClientInterface::Request, contract = QueryRequest_Methods {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest,
        }
        fields {
            pub performRequestCalled: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::QueryRequest>>>,
            pub query: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLQueryOperation>,
        }
        methods {
            virtual(10) fn GetCodeGenInfo() -> __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLOperation>;
            ctor fn New(query: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLQueryOperation>, forceRequestWhenOffline: bool);
            virtual(8) fn PerformRequest();
            virtual(9) fn SupportsClientMutationId() -> bool;
            inst fn _ctor(query: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLQueryOperation>, forceRequestWhenOffline: bool) = ".ctor";
            inst fn add_performRequestCalled(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::QueryRequest>>>);
            inst fn remove_performRequestCalled(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::QueryRequest>>>);
        }
    }
}
