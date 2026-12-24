use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContributeEnvoySink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContributeEnvoySink", feature = "System+Runtime+Remoting+Contexts+IContributeEnvoySink")]
    interface IContributeEnvoySink, contract = IContributeEnvoySink_Methods {
        methods {
            virtual(0) fn GetEnvoySink(obj: __il::Gc<crate::System::MarshalByRefObject>, nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
