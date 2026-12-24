use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLMutationOperation")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLMutationOperation", feature = "OculusStudios+GraphQL+Client+GraphQLMutationOperation")]
    class GraphQLMutationOperation: crate::OculusStudios::GraphQL::Client::GraphQLOperationBase, contract = GraphQLMutationOperation_Methods {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLOperation,
        }
        methods {
            abstract(8) fn GetPersistedQueryID() -> u64;
            ctor fn New();
            inst fn SetData(o: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
