use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLErrorException")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLErrorException", feature = "OculusStudios+GraphQL+Client+GraphQLErrorException")]
    class GraphQLErrorException: __il::Il2CppObject {
        fields {
            pub _Class_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Message_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _StackTrace_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Class() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_StackTrace() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn set_Class(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Message(value: __il::Gc<__il::Il2CppString>);
            inst fn set_StackTrace(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
