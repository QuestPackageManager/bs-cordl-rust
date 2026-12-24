use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLQueryOperation")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLQueryOperation", feature = "OculusStudios+GraphQL+Client+GraphQLQueryOperation")]
    class GraphQLQueryOperation: crate::OculusStudios::GraphQL::Client::GraphQLOperationBase, contract = GraphQLQueryOperation_Methods {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLOperation,
        }
        methods {
            abstract(8) fn GetPersistedQueryID() -> u64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
