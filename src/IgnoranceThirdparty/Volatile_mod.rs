use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceThirdparty+Volatile")]
cordl_type! {
    #[il2cpp("IgnoranceThirdparty", "Volatile", feature = "IgnoranceThirdparty+Volatile")]
    class Volatile: __il::Il2CppObject {
        consts {
            CacheLineSize: i32 = 64i32;
        }
        types {
            #[cfg(feature = "IgnoranceThirdparty+Volatile+PaddedLong")]
            pub PaddedLong = crate::IgnoranceThirdparty::Volatile_PaddedLong;
        }
    }
}
#[cfg(feature = "cordl_class_IgnoranceThirdparty+Volatile+PaddedLong")]
cordl_type! {
    #[il2cpp("IgnoranceThirdparty", "Volatile/PaddedLong", feature = "IgnoranceThirdparty+Volatile+PaddedLong")]
    struct Volatile_PaddedLong, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<128, u64>,
        }
        accessors {
            safe fn _value, set__value: i64 = 0x40;
        }
        methods {
            inst fn AtomicAddAndGet(delta: i64) -> i64;
            inst fn AtomicCompareExchange(newValue: i64, comparand: i64) -> bool;
            inst fn AtomicDecrementAndGet() -> i64;
            inst fn AtomicExchange(newValue: i64) -> i64;
            inst fn AtomicIncrementAndGet() -> i64;
            inst fn ReadAcquireFence() -> i64;
            inst fn ReadCompilerOnlyFence() -> i64;
            inst fn ReadFullFence() -> i64;
            inst fn ReadUnfenced() -> i64;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteCompilerOnlyFence(newValue: i64);
            inst fn WriteFullFence(newValue: i64);
            inst fn WriteReleaseFence(newValue: i64);
            inst fn WriteUnfenced(newValue: i64);
            inst fn _ctor(value: i64) = ".ctor";
        }
    }
}
