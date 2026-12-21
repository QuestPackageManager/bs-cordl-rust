use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Emit+UnmanagedMarshal")]
cordl_type! {
    #[il2cpp("System.Reflection.Emit", "UnmanagedMarshal", feature = "System+Reflection+Emit+UnmanagedMarshal")]
    class UnmanagedMarshal: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
