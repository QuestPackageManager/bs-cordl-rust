use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeAtomicCounter64")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeAtomicCounter64", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeAtomicCounter64")]
    struct UnsafeAtomicCounter64 {
        fields {
            pub Counter: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Add(value: i64) -> i64;
            inst fn AddSat(value: i64, max: i64) -> i64;
            inst fn Reset(value: i64);
            inst fn Sub(value: i64) -> i64;
            inst fn SubSat(value: i64, min: i64) -> i64;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
