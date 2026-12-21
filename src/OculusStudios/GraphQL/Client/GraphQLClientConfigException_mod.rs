use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLClientConfigException")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLClientConfigException", feature = "OculusStudios+GraphQL+Client+GraphQLClientConfigException")]
    class GraphQLClientConfigException: crate::OculusStudios::GraphQL::Client::GraphQLException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
