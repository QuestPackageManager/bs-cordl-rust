use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ServerObjectTerminatorSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ServerObjectTerminatorSink", feature = "System+Runtime+Remoting+Messaging+ServerObjectTerminatorSink")]
    class ServerObjectTerminatorSink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New(nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>);
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(nextSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) = ".ctor";
        }
    }
}
