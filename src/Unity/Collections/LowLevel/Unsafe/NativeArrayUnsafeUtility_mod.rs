use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeArrayUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeArrayUnsafeUtility", feature = "Unity+Collections+LowLevel+Unsafe+NativeArrayUnsafeUtility")]
    class NativeArrayUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn ConvertExistingDataToNativeArray_Il2CppObject_i32_Allocator0<T>(dataPointer: __il::Gc<__il::Il2CppObject>, length: i32, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<T> = "ConvertExistingDataToNativeArray";
            static fn ConvertExistingDataToNativeArray_Span_1_Allocator1<T>(data: crate::System::Span_1<T>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<T> = "ConvertExistingDataToNativeArray";
            static fn GetUnsafeBufferPointerWithoutChecks<T>(nativeArray: crate::Unity::Collections::NativeArray_1<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafePtr<T>(nativeArray: crate::Unity::Collections::NativeArray_1<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnsafeReadOnlyPtr_NativeArray_1_0<T>(nativeArray: crate::Unity::Collections::NativeArray_1<T>) -> __il::Gc<__il::Il2CppObject> = "GetUnsafeReadOnlyPtr";
            static fn GetUnsafeReadOnlyPtr_NativeArray_1_ReadOnly1<T>(nativeArray: crate::Unity::Collections::NativeArray_1_ReadOnly<T>) -> __il::Gc<__il::Il2CppObject> = "GetUnsafeReadOnlyPtr";
        }
    }
}
