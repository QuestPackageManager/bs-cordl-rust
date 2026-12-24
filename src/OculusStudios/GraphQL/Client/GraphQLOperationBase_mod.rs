use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLOperationBase")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLOperationBase", feature = "OculusStudios+GraphQL+Client+GraphQLOperationBase")]
    class GraphQLOperationBase: __il::Il2CppObject, contract = GraphQLOperationBase_Methods {
        fields {
            pub _params: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetParams() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            abstract(5) fn GetVariableNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
