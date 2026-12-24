use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+MutationRequest_1")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "MutationRequest`1", feature = "OculusStudios+GraphQL+Client+MutationRequest_1")]
    class MutationRequest_1<TInputModel>: crate::OculusStudios::GraphQL::Client::MutationRequest, contract = MutationRequest_1_Methods {
        methods {
            ctor fn New(mutation: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLMutationOperation>, inputObject: TInputModel, forceRequestWhenOffline: bool);
            virtual(9) fn SupportsClientMutationId() -> bool;
            inst fn _ctor(mutation: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLMutationOperation>, inputObject: TInputModel, forceRequestWhenOffline: bool) = ".ctor";
        }
    }
}
