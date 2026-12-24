use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+BurstLike")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "BurstLike", feature = "Unity+Collections+LowLevel+Unsafe+BurstLike")]
    class BurstLike: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+BurstLike+SharedStatic")]
            pub SharedStatic = crate::Unity::Collections::LowLevel::Unsafe::BurstLike_SharedStatic;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+BurstLike+SharedStatic_1")]
            pub SharedStatic_1<T> = crate::Unity::Collections::LowLevel::Unsafe::BurstLike_SharedStatic_1<T>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+BurstLike+SharedStatic")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "BurstLike/SharedStatic", feature = "Unity+Collections+LowLevel+Unsafe+BurstLike+SharedStatic")]
    class BurstLike_SharedStatic: __il::Il2CppObject {
        methods {
            static fn GetOrCreateSharedStaticInternal(getHashCode64: i64, getSubHashCode64: i64, sizeOf: u32, alignment: u32) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+BurstLike+SharedStatic_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "BurstLike/SharedStatic`1", feature = "Unity+Collections+LowLevel+Unsafe+BurstLike+SharedStatic_1")]
    struct BurstLike_SharedStatic_1<T> {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn GetOrCreate<TContext>(alignment: u32) -> crate::Unity::Collections::LowLevel::Unsafe::BurstLike_SharedStatic_1<T>;
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Data() -> T as __il::ByRefMut<T>;
        }
    }
}
