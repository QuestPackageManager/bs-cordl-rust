use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+HashHelper")]
cordl_type! {
    #[il2cpp("System.Runtime", "HashHelper", feature = "System+Runtime+HashHelper")]
    class HashHelper: __il::Il2CppObject {
        methods {
            static fn ComputeHash(buffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
