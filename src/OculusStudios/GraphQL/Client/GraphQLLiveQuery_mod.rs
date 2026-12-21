use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLLiveQuery")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLLiveQuery", feature = "OculusStudios+GraphQL+Client+GraphQLLiveQuery")]
    class GraphQLLiveQuery: crate::OculusStudios::GraphQL::Client::GraphQLRequest {
        fields {
            pub Cancelled: bool,
            pub PollingInterval: i32,
            pub TokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
