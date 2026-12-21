use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeArrayExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArrayExtensions", feature = "Unity+Collections+NativeArrayExtensions")]
    class NativeArrayExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+NativeArrayExtensions+NativeArrayStaticId_1")]
            pub NativeArrayStaticId_1<T> = crate::Unity::Collections::NativeArrayExtensions_NativeArrayStaticId_1<T>;
        }
        methods {
            static fn ArraysEqual<T>(container: crate::Unity::Collections::NativeArray_1<T>, other: crate::Unity::Collections::NativeArray_1<T>) -> bool;
            static fn CheckReinterpretSize<T, U>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>);
            static fn Contains_Il2CppObject_i32_U2<T, U>(ptr: __il::Gc<__il::Il2CppObject>, length: i32, value: U) -> bool = "Contains";
            static fn Contains_NativeArray_1_ReadOnly_U1<T, U>(array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>, value: U) -> bool = "Contains";
            static fn Contains_NativeArray_1_U0<T, U>(array: crate::Unity::Collections::NativeArray_1<T>, value: U) -> bool = "Contains";
            static fn CopyFrom_ByRef1<T>(container: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, other: __il::ByRef<crate::Unity::Collections::NativeHashSet_1<T>>) = "CopyFrom";
            static fn CopyFrom_ByRef2<T>(container: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, other: __il::ByRef<crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashSet_1<T>>) = "CopyFrom";
            static fn CopyFrom_NativeList_1_0<T>(container: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, other: crate::Unity::Collections::NativeList_1<T>) = "CopyFrom";
            static fn DisposeCheckAllocator<T>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>);
            static fn IndexOf_Il2CppObject_i32_U2<T, U>(ptr: __il::Gc<__il::Il2CppObject>, length: i32, value: U) -> i32 = "IndexOf";
            static fn IndexOf_NativeArray_1_ReadOnly_U1<T, U>(array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>, value: U) -> i32 = "IndexOf";
            static fn IndexOf_NativeArray_1_U0<T, U>(array: crate::Unity::Collections::NativeArray_1<T>, value: U) -> i32 = "IndexOf";
            static fn Initialize_AllocatorManager_AllocatorHandle0<T>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = "Initialize";
            static fn Initialize_ByRefMut1<T, U>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, length: i32, allocator: __il::ByRefMut<U>, options: crate::Unity::Collections::NativeArrayOptions) = "Initialize";
            static fn Reinterpret<T, U>(array: crate::Unity::Collections::NativeArray_1<T>) -> crate::Unity::Collections::NativeArray_1<U>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeArrayExtensions+NativeArrayStaticId_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArrayExtensions/NativeArrayStaticId`1", feature = "Unity+Collections+NativeArrayExtensions+NativeArrayStaticId_1")]
    struct NativeArrayExtensions_NativeArrayStaticId_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
