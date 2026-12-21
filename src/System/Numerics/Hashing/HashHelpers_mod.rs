use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+Hashing+HashHelpers")]
cordl_type! {
    #[il2cpp("System.Numerics.Hashing", "HashHelpers", feature = "System+Numerics+Hashing+HashHelpers")]
    class HashHelpers: __il::Il2CppObject {
        methods {
            static fn Combine(h1: i32, h2: i32) -> i32;
        }
    }
}
