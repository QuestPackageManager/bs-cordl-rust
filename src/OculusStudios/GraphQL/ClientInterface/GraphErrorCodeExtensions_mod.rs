use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+GraphErrorCodeExtensions")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "GraphErrorCodeExtensions", feature = "OculusStudios+GraphQL+ClientInterface+GraphErrorCodeExtensions")]
    class GraphErrorCodeExtensions: __il::Il2CppObject {
        methods {
            static fn GetGraphQLErrorCode(code: i32) -> crate::OculusStudios::GraphQL::ClientInterface::GraphErrorCode;
            static fn IsGraphQLErrorCode(code: i32) -> bool;
        }
    }
}
