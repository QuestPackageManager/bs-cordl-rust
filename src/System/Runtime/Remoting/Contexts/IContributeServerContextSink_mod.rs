use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContributeServerContextSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContributeServerContextSink", feature = "System+Runtime+Remoting+Contexts+IContributeServerContextSink")]
    interface IContributeServerContextSink, contract = IContributeServerContextSink_Methods {
        methods {
            virtual(0) fn GetServerContextSink(nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
