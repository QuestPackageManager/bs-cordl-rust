use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ArrayExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ArrayExtensions", feature = "UnityEngine+Rendering+ArrayExtensions")]
    class ArrayExtensions: __il::Il2CppObject {
        methods {
            static fn FillArray<T>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, value: __il::ByRef<T>, startIndex: i32, length: i32);
            static fn ResizeArray_ByRefMut_i32_0<T>(array: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, capacity: i32) = "ResizeArray";
            static fn ResizeArray_ByRefMut_i32_1(array: __il::ByRefMut<crate::UnityEngine::Jobs::TransformAccessArray>, capacity: i32) = "ResizeArray";
            static fn ResizeArray_ByRefMut_i32_2<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, capacity: i32) = "ResizeArray";
        }
    }
}
