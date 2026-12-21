use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ServerContextTerminatorSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ServerContextTerminatorSink", feature = "System+Runtime+Remoting+Messaging+ServerContextTerminatorSink")]
    class ServerContextTerminatorSink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New();
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor() = ".ctor";
        }
    }
}
