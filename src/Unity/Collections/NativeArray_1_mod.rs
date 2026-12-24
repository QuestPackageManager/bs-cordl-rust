use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeArray_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArray`1", feature = "Unity+Collections+NativeArray_1")]
    struct NativeArray_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::Unity::Collections::NativeArray_1<T>>,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_Length: i32,
            pub m_AllocatorLabel: crate::Unity::Collections::Allocator,
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeArray_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::NativeArray_1_Enumerator<T>;
            #[cfg(feature = "Unity+Collections+NativeArray_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::NativeArray_1_ReadOnly<T>;
        }
        methods {
            static fn Allocate(length: i32, allocator: crate::Unity::Collections::Allocator, label: crate::Unity::Collections::MemoryLabel, array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>);
            inst fn AsReadOnly() -> crate::Unity::Collections::NativeArray_1_ReadOnly<T>;
            inst fn AsReadOnlySpan() -> crate::System::ReadOnlySpan_1<T>;
            inst fn AsSpan() -> crate::System::Span_1<T>;
            inst fn CopyFrom_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) = "CopyFrom";
            inst fn CopyFrom_NativeArray_1_1(array: crate::Unity::Collections::NativeArray_1<T>) = "CopyFrom";
            static fn CopySafe_Il2CppArray_NativeArray_1_1(src: __il::Gc<__il::Il2CppArray<T>>, srcIndex: i32, dst: crate::Unity::Collections::NativeArray_1<T>, dstIndex: i32, length: i32) = "CopySafe";
            static fn CopySafe_NativeArray_1_Il2CppArray2(src: crate::Unity::Collections::NativeArray_1<T>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<T>>, dstIndex: i32, length: i32) = "CopySafe";
            static fn CopySafe_NativeArray_1_NativeArray_1_0(src: crate::Unity::Collections::NativeArray_1<T>, srcIndex: i32, dst: crate::Unity::Collections::NativeArray_1<T>, dstIndex: i32, length: i32) = "CopySafe";
            static fn CopySafe_NativeArray_1_ReadOnly_Il2CppArray3(src: crate::Unity::Collections::NativeArray_1_ReadOnly<T>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<T>>, dstIndex: i32, length: i32) = "CopySafe";
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>);
            static fn Copy_Il2CppArray_NativeArray_1_1(src: __il::Gc<__il::Il2CppArray<T>>, dst: crate::Unity::Collections::NativeArray_1<T>) = "Copy";
            static fn Copy_NativeArray_1_Il2CppArray2(src: crate::Unity::Collections::NativeArray_1<T>, dst: __il::Gc<__il::Il2CppArray<T>>) = "Copy";
            static fn Copy_NativeArray_1_Il2CppArray_i32_4(src: crate::Unity::Collections::NativeArray_1<T>, dst: __il::Gc<__il::Il2CppArray<T>>, length: i32) = "Copy";
            static fn Copy_NativeArray_1_NativeArray_1_0(src: crate::Unity::Collections::NativeArray_1<T>, dst: crate::Unity::Collections::NativeArray_1<T>) = "Copy";
            static fn Copy_NativeArray_1_NativeArray_1_i32_3(src: crate::Unity::Collections::NativeArray_1<T>, dst: crate::Unity::Collections::NativeArray_1<T>, length: i32) = "Copy";
            static fn Copy_NativeArray_1_ReadOnly_Il2CppArray_i32_5(src: crate::Unity::Collections::NativeArray_1_ReadOnly<T>, dst: __il::Gc<__il::Il2CppArray<T>>, length: i32) = "Copy";
            static fn Copy_NativeArray_1_i32_Il2CppArray_i32_i32_7(src: crate::Unity::Collections::NativeArray_1<T>, srcIndex: i32, dst: __il::Gc<__il::Il2CppArray<T>>, dstIndex: i32, length: i32) = "Copy";
            static fn Copy_NativeArray_1_i32_NativeArray_1_i32_i32_6(src: crate::Unity::Collections::NativeArray_1<T>, srcIndex: i32, dst: crate::Unity::Collections::NativeArray_1<T>, dstIndex: i32, length: i32) = "Copy";
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_NativeArray_1_0(other: crate::Unity::Collections::NativeArray_1<T>) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeArray_1_Enumerator<T>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSubArray(start: i32, length: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn InternalReinterpret<U>(length: i32) -> crate::Unity::Collections::NativeArray_1<U>;
            inst fn Reinterpret_0<U>() -> crate::Unity::Collections::NativeArray_1<U> = "Reinterpret";
            inst fn Reinterpret_i32_1<U>(expectedTypeSize: i32) -> crate::Unity::Collections::NativeArray_1<U> = "Reinterpret";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn _ctor_Il2CppArray_Allocator2(array: __il::Gc<__il::Il2CppArray<T>>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_NativeArray_1_Allocator3(array: crate::Unity::Collections::NativeArray_1<T>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_i32_Allocator_NativeArrayOptions0(length: i32, allocator: crate::Unity::Collections::Allocator, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn _ctor_i32_MemoryLabel_NativeArrayOptions1(length: i32, label: crate::Unity::Collections::MemoryLabel, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            static fn op_Equality(left: crate::Unity::Collections::NativeArray_1<T>, right: crate::Unity::Collections::NativeArray_1<T>) -> bool;
            static fn op_Implicit_ByRef0(source: __il::ByRef<crate::Unity::Collections::NativeArray_1<T>>) -> crate::System::Span_1<T> = "op_Implicit";
            static fn op_Implicit_ByRef1(source: __il::ByRef<crate::Unity::Collections::NativeArray_1<T>>) -> crate::System::ReadOnlySpan_1<T> = "op_Implicit";
            inst fn set_Item(index: i32, value: T);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeArray_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArray`1/Enumerator", feature = "Unity+Collections+NativeArray_1+Enumerator")]
    struct NativeArray_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Array: crate::Unity::Collections::NativeArray_1<T>,
            pub m_Index: i32,
            pub value: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeArray_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArray`1/ReadOnly", feature = "Unity+Collections+NativeArray_1+ReadOnly")]
    struct NativeArray_1_ReadOnly<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_Length: i32,
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeArray_1+ReadOnly+Enumerator")]
            pub Enumerator = crate::Unity::Collections::NativeArray_1_ReadOnly_Enumerator<T>;
        }
        methods {
            inst fn AsReadOnlySpan() -> crate::System::ReadOnlySpan_1<T>;
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeArray_1_ReadOnly_Enumerator<T>;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn UnsafeElementAt(index: i32) -> T as __il::ByRefMut<T>;
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            static fn op_Implicit(source: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<T>>) -> crate::System::ReadOnlySpan_1<T>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeArray_1+ReadOnly+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArray`1/ReadOnly/Enumerator", feature = "Unity+Collections+NativeArray_1+ReadOnly+Enumerator")]
    struct NativeArray_1_ReadOnly_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Array: crate::Unity::Collections::NativeArray_1_ReadOnly<T>,
            pub m_Index: i32,
            pub value: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::ByRef<crate::Unity::Collections::NativeArray_1_ReadOnly<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
