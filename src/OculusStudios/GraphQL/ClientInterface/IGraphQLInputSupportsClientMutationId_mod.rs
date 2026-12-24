use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IGraphQLInputSupportsClientMutationId"
)]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IGraphQLInputSupportsClientMutationId", feature = "OculusStudios+GraphQL+ClientInterface+IGraphQLInputSupportsClientMutationId")]
    interface IGraphQLInputSupportsClientMutationId, contract = IGraphQLInputSupportsClientMutationId_Methods {
        methods {
            virtual(0) fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
