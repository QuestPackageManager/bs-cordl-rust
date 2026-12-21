use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+StackBuilderSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "StackBuilderSink", feature = "System+Runtime+Remoting+Messaging+StackBuilderSink")]
    class StackBuilderSink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _target: __il::Gc<crate::System::MarshalByRefObject>,
            pub _rp: __il::Gc<crate::System::Runtime::Remoting::Proxies::RealProxy>,
        }
        methods {
            inst fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            inst fn CheckParameters(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>);
            inst fn ExecuteAsyncMessage(ob: __il::Gc<__il::Il2CppObject>);
            ctor fn New(obj: __il::Gc<crate::System::MarshalByRefObject>, forceInternalExecute: bool);
            inst fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _AsyncProcessMessage_b__4_0(data: __il::Gc<__il::Il2CppObject>) = "<AsyncProcessMessage>b__4_0";
            inst fn _ctor(obj: __il::Gc<crate::System::MarshalByRefObject>, forceInternalExecute: bool) = ".ctor";
        }
    }
}
