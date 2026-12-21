use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MurmurHash")]
cordl_type! {
    #[il2cpp("", "MurmurHash", feature = "MurmurHash")]
    class MurmurHash: __il::Il2CppObject {
        methods {
            static fn MurmurHash2(key: __il::Gc<__il::Il2CppString>) -> u32;
        }
    }
}
