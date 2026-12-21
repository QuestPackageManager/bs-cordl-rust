use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeSlice_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeSlice`1", feature = "Unity+Collections+NativeSlice_1")]
    struct NativeSlice_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::IEquatable_1<crate::Unity::Collections::NativeSlice_1<T>>,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_Stride: i32,
            pub m_Length: i32,
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeSlice_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::NativeSlice_1_Enumerator<T>;
        }
        methods {
            inst fn CopyFrom(slice: crate::Unity::Collections::NativeSlice_1<T>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_NativeSlice_1_0(other: crate::Unity::Collections::NativeSlice_1<T>) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeSlice_1_Enumerator<T>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_NativeArray_1_1(array: crate::Unity::Collections::NativeArray_1<T>) = ".ctor";
            inst fn _ctor_NativeArray_1_i32_i32_2(array: crate::Unity::Collections::NativeArray_1<T>, start: i32, length: i32) = ".ctor";
            inst fn _ctor_NativeSlice_1_i32_i32_0(slice: crate::Unity::Collections::NativeSlice_1<T>, start: i32, length: i32) = ".ctor";
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            inst fn get_Stride() -> i32;
            static fn op_Implicit(array: crate::Unity::Collections::NativeArray_1<T>) -> crate::Unity::Collections::NativeSlice_1<T>;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeSlice_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeSlice`1/Enumerator", feature = "Unity+Collections+NativeSlice_1+Enumerator")]
    struct NativeSlice_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Array: crate::Unity::Collections::NativeSlice_1<T>,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
