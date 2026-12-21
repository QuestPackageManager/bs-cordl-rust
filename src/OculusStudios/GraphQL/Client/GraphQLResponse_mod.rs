use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLResponse")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLResponse", feature = "OculusStudios+GraphQL+Client+GraphQLResponse")]
    class GraphQLResponse: __il::Il2CppObject {
        fields {
            pub data: __il::Gc<__il::Il2CppString>,
            pub error: __il::Gc<__il::Il2CppString>,
            pub queryName: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub _cordl_size: i64,
            pub latency: f32,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
