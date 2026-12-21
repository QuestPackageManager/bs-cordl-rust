use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ClientActivatedIdentity")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ClientActivatedIdentity", feature = "System+Runtime+Remoting+ClientActivatedIdentity")]
    class ClientActivatedIdentity: crate::System::Runtime::Remoting::ServerIdentity {
        fields {
            pub _targetThis: __il::Gc<crate::System::MarshalByRefObject>,
        }
        methods {
            virtual(7) fn AsyncObjectProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            inst fn GetServerObject() -> __il::Gc<crate::System::MarshalByRefObject>;
            ctor fn New(objectUri: __il::Gc<__il::Il2CppString>, objectType: __il::Gc<crate::System::Type>);
            virtual(5) fn OnLifetimeExpired();
            inst fn SetClientProxy(obj: __il::Gc<crate::System::MarshalByRefObject>);
            virtual(6) fn SyncObjectProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(objectUri: __il::Gc<__il::Il2CppString>, objectType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
