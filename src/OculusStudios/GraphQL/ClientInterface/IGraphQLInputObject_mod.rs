use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IGraphQLInputObject")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IGraphQLInputObject", feature = "OculusStudios+GraphQL+ClientInterface+IGraphQLInputObject")]
    interface IGraphQLInputObject, contract = IGraphQLInputObject_Methods {
        methods {
            virtual(0) fn GetParams() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
        }
    }
}
