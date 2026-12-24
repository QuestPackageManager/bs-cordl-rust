use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IMessageSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IMessageSink", feature = "System+Runtime+Remoting+Messaging+IMessageSink")]
    interface IMessageSink, contract = IMessageSink_Methods {
        methods {
            virtual(1) fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            virtual(0) fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
        }
    }
}
