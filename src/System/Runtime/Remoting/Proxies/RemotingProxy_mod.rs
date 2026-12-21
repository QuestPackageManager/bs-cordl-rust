use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Proxies+RemotingProxy")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Proxies", "RemotingProxy", feature = "System+Runtime+Remoting+Proxies+RemotingProxy")]
    class RemotingProxy: crate::System::Runtime::Remoting::Proxies::RealProxy {
        implements {
            crate::System::Runtime::Remoting::IRemotingTypeInfo,
        }
        fields {
            pub _sink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub _hasEnvoySink: bool,
            pub _ctorCall: __il::Gc<crate::System::Runtime::Remoting::Messaging::ConstructionCall>,
        }
        methods {
            inst fn ActivateRemoteObject(request: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn AttachIdentity(identity: __il::Gc<crate::System::Runtime::Remoting::Identity>);
            inst fn CanCastTo(fromType: __il::Gc<crate::System::Type>, o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(1) fn Finalize();
            virtual(5) fn Invoke(request: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            ctor fn New_ClientIdentity0(_cordl_type: __il::Gc<crate::System::Type>, identity: __il::Gc<crate::System::Runtime::Remoting::ClientIdentity>);
            ctor fn New_Il2CppString_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, activationUrl: __il::Gc<__il::Il2CppString>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor_ClientIdentity0(_cordl_type: __il::Gc<crate::System::Type>, identity: __il::Gc<crate::System::Runtime::Remoting::ClientIdentity>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, activationUrl: __il::Gc<__il::Il2CppString>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
