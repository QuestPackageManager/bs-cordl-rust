use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ServerObjectReplySink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ServerObjectReplySink", feature = "System+Runtime+Remoting+Messaging+ServerObjectReplySink")]
    class ServerObjectReplySink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _identity: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New(identity: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>);
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(identity: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) = ".ctor";
        }
    }
}
