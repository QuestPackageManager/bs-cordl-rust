use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLRequest")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLRequest", feature = "OculusStudios+GraphQL+Client+GraphQLRequest")]
    class GraphQLRequest: __il::Il2CppObject, contract = GraphQLRequest_Methods {
        fields {
            pub operationName: __il::Gc<__il::Il2CppString>,
            pub document: __il::Gc<__il::Il2CppString>,
            pub docId: __il::Gc<__il::Il2CppString>,
            pub variables: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
            pub files: __il::Gc<crate::System::Collections::Generic::List_1<crate::OculusStudios::GraphQL::Client::MultipartFile>>,
            pub _cordl_size: i64,
            pub graphqlType: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
