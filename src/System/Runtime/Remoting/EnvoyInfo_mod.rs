use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+EnvoyInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "EnvoyInfo", feature = "System+Runtime+Remoting+EnvoyInfo")]
    class EnvoyInfo: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::IEnvoyInfo,
        }
        fields {
            pub envoySinks: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
        }
        methods {
            ctor fn New(sinks: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>);
            inst fn _ctor(sinks: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) = ".ctor";
            inst fn get_EnvoySinks() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
