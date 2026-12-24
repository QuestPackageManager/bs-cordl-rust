use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IGraphQLOperationSupportsClientMutationId"
)]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IGraphQLOperationSupportsClientMutationId", feature = "OculusStudios+GraphQL+ClientInterface+IGraphQLOperationSupportsClientMutationId")]
    interface IGraphQLOperationSupportsClientMutationId, contract = IGraphQLOperationSupportsClientMutationId_Methods {
        methods {
            virtual(0) fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
