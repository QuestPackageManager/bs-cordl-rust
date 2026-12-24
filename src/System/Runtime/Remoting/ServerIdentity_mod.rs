use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ServerIdentity")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ServerIdentity", feature = "System+Runtime+Remoting+ServerIdentity")]
    class ServerIdentity: crate::System::Runtime::Remoting::Identity, contract = ServerIdentity_Methods {
        fields {
            pub _objectType: __il::Gc<crate::System::Type>,
            pub _serverObject: __il::Gc<crate::System::MarshalByRefObject>,
            pub _serverSink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>,
            pub _lease: __il::Gc<crate::System::Runtime::Remoting::Lifetime::Lease>,
        }
        methods {
            abstract(7) fn AsyncObjectProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            inst fn AttachServerObject(serverObject: __il::Gc<crate::System::MarshalByRefObject>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>);
            virtual(4) fn CreateObjRef(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef>;
            inst fn DisposeServerObject();
            ctor fn New(objectUri: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, objectType: __il::Gc<crate::System::Type>);
            virtual(5) fn OnLifetimeExpired();
            inst fn StartTrackingLifetime(lease: __il::Gc<crate::System::Runtime::Remoting::Lifetime::ILease>);
            abstract(6) fn SyncObjectProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _ctor(objectUri: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, objectType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Context() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            inst fn get_Lease() -> __il::Gc<crate::System::Runtime::Remoting::Lifetime::Lease>;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
            inst fn set_Context(value: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>);
        }
    }
}
