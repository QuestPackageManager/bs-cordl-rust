use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+TryFaultHandler")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "TryFaultHandler", feature = "System+Linq+Expressions+Interpreter+TryFaultHandler")]
    class TryFaultHandler: __il::Il2CppObject {
        fields {
            pub TryStartIndex: i32,
            pub TryEndIndex: i32,
            pub FinallyStartIndex: i32,
            pub FinallyEndIndex: i32,
        }
        methods {
            ctor fn New(tryStart: i32, tryEnd: i32, finallyStart: i32, finallyEnd: i32);
            inst fn _ctor(tryStart: i32, tryEnd: i32, finallyStart: i32, finallyEnd: i32) = ".ctor";
        }
    }
}
