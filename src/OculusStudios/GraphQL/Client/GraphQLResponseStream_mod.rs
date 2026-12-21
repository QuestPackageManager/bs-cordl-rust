use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLResponseStream")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLResponseStream", feature = "OculusStudios+GraphQL+Client+GraphQLResponseStream")]
    class GraphQLResponseStream: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub OnCancelled: __il::Gc<crate::System::Action>,
            pub OnConnectionClosed: __il::Gc<crate::System::Action>,
            pub _responseCallbackSync: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>>>,
            pub _responseCallback: __il::Gc<crate::System::Func_2<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>, __il::Gc<crate::System::Threading::Tasks::Task>>>,
            pub _InitialResponse_k__BackingField: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>,
        }
        consts {
            INITIAL: &'static str = "Initial";
            UPDATED: &'static str = "Updated";
        }
        methods {
            inst fn Cancel();
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            inst fn NoteConnectionClosed();
            inst fn PostResponse(response: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>);
            inst fn SetResponseCallback_Action_1_0(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>>>) = "SetResponseCallback";
            inst fn SetResponseCallback_Func_2_1(callback: __il::Gc<crate::System::Func_2<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>, __il::Gc<crate::System::Threading::Tasks::Task>>>) = "SetResponseCallback";
            inst fn _ctor() = ".ctor";
            inst fn add_OnCancelled(value: __il::Gc<crate::System::Action>);
            inst fn add_OnConnectionClosed(value: __il::Gc<crate::System::Action>);
            inst fn get_InitialResponse() -> __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>;
            inst fn remove_OnCancelled(value: __il::Gc<crate::System::Action>);
            inst fn remove_OnConnectionClosed(value: __il::Gc<crate::System::Action>);
            inst fn set_InitialResponse(value: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>);
        }
    }
}
