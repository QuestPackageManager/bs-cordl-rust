use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IGraphQLOperation")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IGraphQLOperation", feature = "OculusStudios+GraphQL+ClientInterface+IGraphQLOperation")]
    interface IGraphQLOperation, contract = IGraphQLOperation_Methods {
        methods {
            virtual(1) fn GetParams() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            virtual(0) fn GetPersistedQueryID() -> u64;
        }
    }
}
