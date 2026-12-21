use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CADObjRef")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CADObjRef", feature = "System+Runtime+Remoting+Messaging+CADObjRef")]
    class CADObjRef: __il::Il2CppObject {
        fields {
            pub objref: __il::Gc<crate::System::Runtime::Remoting::ObjRef>,
            pub SourceDomain: i32,
            pub TypeInfo: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(o: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, sourceDomain: i32);
            inst fn _ctor(o: __il::Gc<crate::System::Runtime::Remoting::ObjRef>, sourceDomain: i32) = ".ctor";
        }
    }
}
