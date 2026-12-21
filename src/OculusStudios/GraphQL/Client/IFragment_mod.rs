use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+IFragment")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "IFragment", feature = "OculusStudios+GraphQL+Client+IFragment")]
    interface IFragment {
        methods {
            virtual(0) fn CovertNestedFragments(json: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            virtual(1) fn GetNestedFragment() -> __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLModel>;
        }
    }
}
