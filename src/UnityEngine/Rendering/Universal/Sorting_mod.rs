use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Sorting")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Sorting", feature = "UnityEngine+Rendering+Universal+Sorting")]
    struct Sorting, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn InsertionSort_Func_3_0<T>(data: __il::Gc<__il::Il2CppArray<T>>, compare: __il::Gc<crate::System::Func_3<T, T, i32>>) = "InsertionSort";
            static fn InsertionSort_i32_i32_Func_3_1<T>(data: __il::Gc<__il::Il2CppArray<T>>, start: i32, end: i32, compare: __il::Gc<crate::System::Func_3<T, T, i32>>) = "InsertionSort";
            static fn Median3Pivot<T>(data: __il::Gc<__il::Il2CppArray<T>>, start: i32, pivot: i32, end: i32, compare: __il::Gc<crate::System::Func_3<T, T, i32>>) -> T;
            static fn Partition<T>(data: __il::Gc<__il::Il2CppArray<T>>, start: i32, end: i32, compare: __il::Gc<crate::System::Func_3<T, T, i32>>) -> i32;
            static fn QuickSort_Func_3_0<T>(data: __il::Gc<__il::Il2CppArray<T>>, compare: __il::Gc<crate::System::Func_3<T, T, i32>>) = "QuickSort";
            static fn QuickSort_i32_i32_Func_3_1<T>(data: __il::Gc<__il::Il2CppArray<T>>, start: i32, end: i32, compare: __il::Gc<crate::System::Func_3<T, T, i32>>) = "QuickSort";
            static fn _Median3Pivot_g__Swap_4_0<T>(a: i32, b: i32, arg2: __il::ByRefMut<__il::ValueTypePadding<8>>) = "<Median3Pivot>g__Swap|4_0";
        }
    }
}
