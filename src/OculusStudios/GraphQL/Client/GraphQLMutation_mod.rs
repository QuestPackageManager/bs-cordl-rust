use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLMutation")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLMutation", feature = "OculusStudios+GraphQL+Client+GraphQLMutation")]
    class GraphQLMutation: crate::OculusStudios::GraphQL::Client::GraphQLRequest {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
