use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SmallBufferPool")]
cordl_type! {
    #[il2cpp("", "SmallBufferPool", feature = "SmallBufferPool")]
    class SmallBufferPool: __il::Il2CppObject {
        fields {
            pub _cacheSmall: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<u8>>>>,
            pub _cacheMedium: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<u8>>>>,
            pub _cacheLarge: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<u8>>>>,
            pub _cacheMax: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<u8>>>>,
        }
        consts {
            kCacheLargeMaxCapacity: i32 = 16i32;
            kCacheLargeSize: i32 = 2048i32;
            kCacheMaxMaxCapacity: i32 = 8i32;
            kCacheMaxSize: i32 = 4096i32;
            kCacheMediumMaxCapacity: i32 = 32i32;
            kCacheMediumSize: i32 = 1024i32;
            kCacheSmallMaxCapacity: i32 = 128i32;
            kCacheSmallSize: i32 = 512i32;
        }
        methods {
            inst fn GetBuffer(length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn ReleaseBufferInternal(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ReleaseBuffer_ByRefMut1(buffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>) = "ReleaseBuffer";
            inst fn ReleaseBuffer_Il2CppArray0(buffer: __il::Gc<__il::Il2CppArray<u8>>) = "ReleaseBuffer";
            inst fn _ctor() = ".ctor";
        }
    }
}
