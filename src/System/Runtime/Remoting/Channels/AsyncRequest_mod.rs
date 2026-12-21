use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+AsyncRequest")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "AsyncRequest", feature = "System+Runtime+Remoting+Channels+AsyncRequest")]
    class AsyncRequest: __il::Il2CppObject {
        fields {
            pub ReplySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub MsgRequest: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>,
        }
        methods {
            ctor fn New(msgRequest: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>);
            inst fn _ctor(msgRequest: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) = ".ctor";
        }
    }
}
