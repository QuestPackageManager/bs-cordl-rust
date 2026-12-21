use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+IGraphQLClientTransport")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "IGraphQLClientTransport", feature = "OculusStudios+GraphQL+Client+IGraphQLClientTransport")]
    interface IGraphQLClientTransport {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn ExecuteAsync(request: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>, mainThreadExecutor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>>>;
        }
    }
}
