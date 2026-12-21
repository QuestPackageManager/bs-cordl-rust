use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLQuery")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLQuery", feature = "OculusStudios+GraphQL+Client+GraphQLQuery")]
    class GraphQLQuery: crate::OculusStudios::GraphQL::Client::GraphQLRequest {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
