use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicArrayExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicArrayExtensions", feature = "UnityEngine+Rendering+DynamicArrayExtensions")]
    class DynamicArrayExtensions: __il::Il2CppObject {
        methods {
            static fn Partition_DynamicArray_1_SortComparer1<T>(data: crate::System::Span_1<T>, left: i32, right: i32, comparer: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1_SortComparer<T>>) -> i32 = "Partition";
            static fn Partition_Span_1_i32_i32_0<T>(data: crate::System::Span_1<T>, left: i32, right: i32) -> i32 = "Partition";
            static fn QuickSort_DynamicArray_1_2<T>(array: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>) = "QuickSort";
            static fn QuickSort_DynamicArray_1_DynamicArray_1_SortComparer3<T>(array: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>, comparer: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1_SortComparer<T>>) = "QuickSort";
            static fn QuickSort_Span_1_i32_i32_0<T>(data: crate::System::Span_1<T>, left: i32, right: i32) = "QuickSort";
            static fn QuickSort_Span_1_i32_i32_DynamicArray_1_SortComparer1<T>(data: crate::System::Span_1<T>, left: i32, right: i32, comparer: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1_SortComparer<T>>) = "QuickSort";
        }
    }
}
