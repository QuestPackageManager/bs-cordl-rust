use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+RequestStateExtensions")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "RequestStateExtensions", feature = "OculusStudios+GraphQL+ClientInterface+RequestStateExtensions")]
    class RequestStateExtensions: __il::Il2CppObject {
        methods {
            static fn ToVerboseLogFormat(state: crate::OculusStudios::GraphQL::ClientInterface::RequestState) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
