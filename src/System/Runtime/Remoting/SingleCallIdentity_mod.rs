use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+SingleCallIdentity")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "SingleCallIdentity", feature = "System+Runtime+Remoting+SingleCallIdentity")]
    class SingleCallIdentity: crate::System::Runtime::Remoting::ServerIdentity {
        methods {
            virtual(7) fn AsyncObjectProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            ctor fn New(objectUri: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, objectType: __il::Gc<crate::System::Type>);
            virtual(6) fn SyncObjectProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(objectUri: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, objectType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
