use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLRequestExceptionRateLimitExceeded"
)]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLRequestExceptionRateLimitExceeded", feature = "OculusStudios+GraphQL+Client+GraphQLRequestExceptionRateLimitExceeded")]
    class GraphQLRequestExceptionRateLimitExceeded: crate::OculusStudios::GraphQL::Client::GraphQLRequestException {
        methods {
            ctor fn New(errorCode: i32, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(errorCode: i32, message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
