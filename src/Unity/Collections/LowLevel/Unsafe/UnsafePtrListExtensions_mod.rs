use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafePtrListExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafePtrListExtensions", feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrListExtensions")]
    class UnsafePtrListExtensions: __il::Il2CppObject {
        methods {
            static fn ListData<T>(from: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>>) -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::System::IntPtr> as __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::System::IntPtr>>;
            static fn ListDataRO<T>(from: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>) -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<crate::System::IntPtr>;
        }
    }
}
