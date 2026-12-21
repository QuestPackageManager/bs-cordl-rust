use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+RequestType")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "RequestType")]
    enum RequestType: u8 {
        Mutation = 2u8,
        Query = 1u8,
        Unknown = 0u8,
    }
}
