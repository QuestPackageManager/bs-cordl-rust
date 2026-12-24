use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+IFragment")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "IFragment", feature = "OculusStudios+GraphQL+Client+IFragment")]
    interface IFragment, contract = IFragment_Methods {
        methods {
            virtual(0) fn CovertNestedFragments(json: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(1) fn GetNestedFragments() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLModel>>>;
        }
    }
}
