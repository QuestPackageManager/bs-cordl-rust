use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+DisposerReplySink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "DisposerReplySink", feature = "System+Runtime+Remoting+DisposerReplySink")]
    class DisposerReplySink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _next: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _disposable: __il::Gc<crate::System::IDisposable>,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New(next: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>, disposable: __il::Gc<crate::System::IDisposable>);
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(next: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>, disposable: __il::Gc<crate::System::IDisposable>) = ".ctor";
        }
    }
}
