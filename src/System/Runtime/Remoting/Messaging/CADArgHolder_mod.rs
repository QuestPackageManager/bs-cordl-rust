use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CADArgHolder")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CADArgHolder", feature = "System+Runtime+Remoting+Messaging+CADArgHolder")]
    class CADArgHolder: __il::Il2CppObject {
        fields {
            pub index: i32,
        }
        methods {
            ctor fn New(i: i32);
            inst fn _ctor(i: i32) = ".ctor";
        }
    }
}
