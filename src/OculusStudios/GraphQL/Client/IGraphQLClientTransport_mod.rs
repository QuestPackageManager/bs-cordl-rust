use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+IGraphQLClientTransport")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "IGraphQLClientTransport", feature = "OculusStudios+GraphQL+Client+IGraphQLClientTransport")]
    interface IGraphQLClientTransport, contract = IGraphQLClientTransport_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn ExecuteAsync(request: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>, mainThreadExecutor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>>>;
            virtual(1) fn get_CustomAppHeaders() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            virtual(2) fn set_CustomAppHeaders(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
