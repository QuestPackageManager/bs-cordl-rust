use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLResponseParseException")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLResponseParseException", feature = "OculusStudios+GraphQL+Client+GraphQLResponseParseException")]
    class GraphQLResponseParseException: crate::OculusStudios::GraphQL::Client::GraphQLException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
