use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+DotAtomReader")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "DotAtomReader", feature = "System+Net+Mail+DotAtomReader")]
    class DotAtomReader: __il::Il2CppObject {
        methods {
            static fn ReadReverse(data: __il::Gc<__il::Il2CppString>, index: i32) -> i32;
        }
    }
}
