use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+MutationRequest")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "MutationRequest", feature = "OculusStudios+GraphQL+Client+MutationRequest")]
    class MutationRequest: crate::OculusStudios::GraphQL::ClientInterface::Request, contract = MutationRequest_Methods {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest,
        }
        fields {
            pub performRequestCalled: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::MutationRequest>>>,
            pub mutation: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLMutationOperation>,
        }
        methods {
            virtual(10) fn GetCodeGenInfo() -> __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLOperation>;
            ctor fn New(mutation: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLMutationOperation>, forceRequestWhenOffline: bool);
            virtual(8) fn PerformRequest();
            virtual(9) fn SupportsClientMutationId() -> bool;
            inst fn _ctor(mutation: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLMutationOperation>, forceRequestWhenOffline: bool) = ".ctor";
            inst fn add_performRequestCalled(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::MutationRequest>>>);
            inst fn remove_performRequestCalled(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::MutationRequest>>>);
        }
    }
}
