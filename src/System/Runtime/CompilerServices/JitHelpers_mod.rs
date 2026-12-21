use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+JitHelpers")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "JitHelpers", feature = "System+Runtime+CompilerServices+JitHelpers")]
    class JitHelpers: __il::Il2CppObject {
        methods {
            static fn UnsafeCast<T>(o: __il::Gc<__il::Il2CppObject>) -> T;
            static fn UnsafeEnumCast<T>(val: T) -> i32;
            static fn UnsafeEnumCastLong<T>(val: T) -> i64;
        }
    }
}
