use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+CrossContextChannel")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "CrossContextChannel", feature = "System+Runtime+Remoting+Contexts+CrossContextChannel")]
    class CrossContextChannel: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        types {
            #[cfg(feature = "System+Runtime+Remoting+Contexts+CrossContextChannel+ContextRestoreSink")]
            pub ContextRestoreSink = crate::System::Runtime::Remoting::Contexts::CrossContextChannel_ContextRestoreSink;
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New();
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Remoting+Contexts+CrossContextChannel+ContextRestoreSink"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "CrossContextChannel/ContextRestoreSink", feature = "System+Runtime+Remoting+Contexts+CrossContextChannel+ContextRestoreSink")]
    class CrossContextChannel_ContextRestoreSink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _next: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>,
            pub _call: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New(next: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, call: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>);
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(next: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, call: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) = ".ctor";
        }
    }
}
