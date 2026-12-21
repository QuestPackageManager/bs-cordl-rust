use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeKeyValueArrays_2")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeKeyValueArrays`2", feature = "Unity+Collections+NativeKeyValueArrays_2")]
    struct NativeKeyValueArrays_2<TKey, TValue> {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub Keys: crate::Unity::Collections::NativeArray_1<TKey>,
            pub Values: crate::Unity::Collections::NativeArray_1<TValue>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn _ctor(length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_Length() -> i32;
        }
    }
}
