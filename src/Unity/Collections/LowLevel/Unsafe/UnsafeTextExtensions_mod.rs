use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeTextExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeTextExtensions", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeTextExtensions")]
    class UnsafeTextExtensions: __il::Il2CppObject {
        methods {
            static fn AsUnsafeListOfBytes(text: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>) -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<u8> as __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<u8>>;
            static fn AsUnsafeListOfBytesRO(text: crate::Unity::Collections::LowLevel::Unsafe::UnsafeText) -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<u8>;
        }
    }
}
