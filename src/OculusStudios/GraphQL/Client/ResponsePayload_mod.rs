use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+ResponsePayload")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "ResponsePayload", feature = "OculusStudios+GraphQL+Client+ResponsePayload")]
    class ResponsePayload: __il::Il2CppObject {
        fields {
            pub _error_k__BackingField: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>,
            pub _errors_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>>>,
            pub _data_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_data() -> __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>;
            inst fn get_error() -> __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>;
            inst fn get_errors() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>>>;
            inst fn set_data(value: __il::Gc<crate::Newtonsoft::Json::Linq::JRaw>);
            inst fn set_error(value: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>);
            inst fn set_errors(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>>>);
        }
    }
}
