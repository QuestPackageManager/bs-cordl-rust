use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Operators")]
cordl_type! {
    #[il2cpp("System.Data", "Operators", feature = "System+Data+Operators")]
    class Operators: __il::Il2CppObject {
        methods {
            static fn IsArithmetical(op: i32) -> bool;
            static fn IsLogical(op: i32) -> bool;
            static fn IsRelational(op: i32) -> bool;
            static fn Priority(op: i32) -> i32;
            static fn ToString(op: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
