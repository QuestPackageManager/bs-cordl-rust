use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LocalVariable")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LocalVariable", feature = "System+Linq+Expressions+Interpreter+LocalVariable")]
    class LocalVariable: __il::Il2CppObject {
        fields {
            pub Index: i32,
            pub _flags: i32,
        }
        methods {
            ctor fn New(index: i32, closure: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(index: i32, closure: bool) = ".ctor";
            inst fn get_InClosure() -> bool;
            inst fn get_IsBoxed() -> bool;
            inst fn set_IsBoxed(value: bool);
        }
    }
}
