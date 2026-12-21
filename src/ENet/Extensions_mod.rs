use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Extensions")]
cordl_type! {
    #[il2cpp("ENet", "Extensions", feature = "ENet+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn StringLength(data: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
        }
    }
}
