use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ClientIdentity")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ClientIdentity", feature = "System+Runtime+Remoting+ClientIdentity")]
    class ClientIdentity: crate::System::Runtime::Remoting::Identity {
        fields {
            pub _proxyReference: __il::Gc<crate::System::WeakReference>,
        }
        methods {
            virtual(4) fn CreateObjRef(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef>;
            ctor fn New(objectUri: __il::Gc<__il::Il2CppString>, objRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>);
            inst fn _ctor(objectUri: __il::Gc<__il::Il2CppString>, objRef: __il::Gc<crate::System::Runtime::Remoting::ObjRef>) = ".ctor";
            inst fn get_ClientProxy() -> __il::Gc<crate::System::MarshalByRefObject>;
            inst fn get_TargetUri() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ClientProxy(value: __il::Gc<crate::System::MarshalByRefObject>);
        }
    }
}
