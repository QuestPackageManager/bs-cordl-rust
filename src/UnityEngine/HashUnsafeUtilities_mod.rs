use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HashUnsafeUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine", "HashUnsafeUtilities", feature = "UnityEngine+HashUnsafeUtilities")]
    class HashUnsafeUtilities: __il::Il2CppObject {
        methods {
            static fn ComputeHash128_Il2CppObject0(data: __il::Gc<__il::Il2CppObject>, dataSize: u64, hash1: __il::Gc<__il::Il2CppObject>, hash2: __il::Gc<__il::Il2CppObject>) = "ComputeHash128";
            static fn ComputeHash128_Il2CppObject_u64_Il2CppObject1(data: __il::Gc<__il::Il2CppObject>, dataSize: u64, hash: __il::Gc<__il::Il2CppObject>) = "ComputeHash128";
        }
    }
}
