use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ClientContextTerminatorSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ClientContextTerminatorSink", feature = "System+Runtime+Remoting+Messaging+ClientContextTerminatorSink")]
    class ClientContextTerminatorSink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>);
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) = ".ctor";
        }
    }
}
