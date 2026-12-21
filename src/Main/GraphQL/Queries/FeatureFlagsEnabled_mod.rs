use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Main+GraphQL+Queries+FeatureFlagsEnabled")]
cordl_type! {
    #[il2cpp("Main.GraphQL.Queries", "FeatureFlagsEnabled", feature = "Main+GraphQL+Queries+FeatureFlagsEnabled")]
    class FeatureFlagsEnabled: crate::OculusStudios::GraphQL::Client::GraphQLQueryOperation {
        methods {
            virtual(8) fn GetPersistedQueryID() -> u64;
            virtual(5) fn GetVariableNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Features() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn set_Features(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
