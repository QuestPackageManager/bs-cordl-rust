use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MarshalByRefObject")]
cordl_type! {
    #[il2cpp("System", "MarshalByRefObject", feature = "System+MarshalByRefObject")]
    class MarshalByRefObject: __il::Il2CppObject, contract = MarshalByRefObject_Methods {
        fields {
            pub _identity: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(4) fn CreateObjRef(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ObjRef>;
            virtual(5) fn InitializeLifetimeService() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ObjectIdentity() -> __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>;
            inst fn set_ObjectIdentity(value: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>);
        }
    }
}
