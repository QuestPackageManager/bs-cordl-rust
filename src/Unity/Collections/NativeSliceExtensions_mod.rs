use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeSliceExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeSliceExtensions", feature = "Unity+Collections+NativeSliceExtensions")]
    class NativeSliceExtensions: __il::Il2CppObject {
        methods {
            static fn Slice_NativeArray_1_0<T>(thisArray: crate::Unity::Collections::NativeArray_1<T>, start: i32, length: i32) -> crate::Unity::Collections::NativeSlice_1<T> = "Slice";
            static fn Slice_NativeSlice_1_1<T>(thisSlice: crate::Unity::Collections::NativeSlice_1<T>, start: i32, length: i32) -> crate::Unity::Collections::NativeSlice_1<T> = "Slice";
        }
    }
}
