use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContributeObjectSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContributeObjectSink", feature = "System+Runtime+Remoting+Contexts+IContributeObjectSink")]
    interface IContributeObjectSink, contract = IContributeObjectSink_Methods {
        methods {
            virtual(0) fn GetObjectSink(obj: __il::Gc<crate::System::MarshalByRefObject>, nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
