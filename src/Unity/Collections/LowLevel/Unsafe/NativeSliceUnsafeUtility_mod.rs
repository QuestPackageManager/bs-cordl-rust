use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeSliceUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeSliceUnsafeUtility", feature = "Unity+Collections+LowLevel+Unsafe+NativeSliceUnsafeUtility")]
    class NativeSliceUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn ConvertExistingDataToNativeSlice<T>(dataPointer: __il::Gc<__il::Il2CppObject>, stride: i32, length: i32) -> crate::Unity::Collections::NativeSlice_1<T>;
            static fn GetUnsafePtr<T>(nativeSlice: crate::Unity::Collections::NativeSlice_1<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafeReadOnlyPtr<T>(nativeSlice: crate::Unity::Collections::NativeSlice_1<T>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
