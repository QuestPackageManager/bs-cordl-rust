use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+EmptyResponseObject")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "EmptyResponseObject", feature = "OculusStudios+GraphQL+ClientInterface+EmptyResponseObject")]
    class EmptyResponseObject: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLModel,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
