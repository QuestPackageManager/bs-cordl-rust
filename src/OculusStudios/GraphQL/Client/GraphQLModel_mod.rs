use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLModel")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLModel", feature = "OculusStudios+GraphQL+Client+GraphQLModel")]
    class GraphQLModel: __il::Il2CppObject, contract = GraphQLModel_Methods {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLModel,
        }
        consts {
            UNKNOWN_ENUM_VALUE: &'static str = "__UnknownValue";
        }
        methods {
            inst fn ConvertString2Enum_Il2CppString0<T>(str: __il::Gc<__il::Il2CppString>) -> T = "ConvertString2Enum";
            inst fn ConvertString2Enum_List_1_1<T>(strList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "ConvertString2Enum";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
