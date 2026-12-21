use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+BurstRuntime")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "BurstRuntime", feature = "Unity+Collections+LowLevel+Unsafe+BurstRuntime")]
    class BurstRuntime: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+BurstRuntime+HashCode64_1")]
            pub HashCode64_1<T> = crate::Unity::Collections::LowLevel::Unsafe::BurstRuntime_HashCode64_1<T>;
        }
        methods {
            static fn GetHashCode64<T>() -> i64;
            static fn HashStringWithFNV1A64(text: __il::Gc<__il::Il2CppString>) -> i64;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+BurstRuntime+HashCode64_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "BurstRuntime/HashCode64`1", feature = "Unity+Collections+LowLevel+Unsafe+BurstRuntime+HashCode64_1")]
    struct BurstRuntime_HashCode64_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
