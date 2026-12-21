use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeAtomicCounter32")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeAtomicCounter32", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeAtomicCounter32")]
    struct UnsafeAtomicCounter32 {
        fields {
            pub Counter: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Add(value: i32) -> i32;
            inst fn AddSat(value: i32, max: i32) -> i32;
            inst fn Reset(value: i32);
            inst fn Sub(value: i32) -> i32;
            inst fn SubSat(value: i32, min: i32) -> i32;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
