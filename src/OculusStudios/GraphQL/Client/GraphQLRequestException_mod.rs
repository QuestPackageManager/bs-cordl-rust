use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLRequestException")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLRequestException", feature = "OculusStudios+GraphQL+Client+GraphQLRequestException")]
    class GraphQLRequestException: crate::OculusStudios::GraphQL::Client::GraphQLException, fields_at = 0x8c {
        fields {
            pub graphErrorCode: crate::OculusStudios::GraphQL::ClientInterface::GraphErrorCode,
            pub errorCode: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_Il2CppString2(errorCode: i32, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_Il2CppString2(errorCode: i32, message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
