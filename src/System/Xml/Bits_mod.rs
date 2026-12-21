use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Bits")]
cordl_type! {
    #[il2cpp("System.Xml", "Bits", feature = "System+Xml+Bits")]
    class Bits: __il::Il2CppObject {
        methods {
            static fn Count(num: u32) -> i32;
            static fn LeastPosition(num: u32) -> i32;
        }
    }
}
