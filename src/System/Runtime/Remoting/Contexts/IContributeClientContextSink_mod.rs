use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContributeClientContextSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContributeClientContextSink", feature = "System+Runtime+Remoting+Contexts+IContributeClientContextSink")]
    interface IContributeClientContextSink, contract = IContributeClientContextSink_Methods {
        methods {
            virtual(0) fn GetClientContextSink(nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
