use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AsyncRequestNativeArrayData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AsyncRequestNativeArrayData", feature = "UnityEngine+Rendering+AsyncRequestNativeArrayData")]
    struct AsyncRequestNativeArrayData {
        fields {
            pub nativeArrayBuffer: __il::Gc<__il::Il2CppObject>,
            pub lengthInBytes: i64,
        }
        methods {
            static fn CreateAndCheckAccess<T>(array: crate::Unity::Collections::NativeArray_1<T>) -> crate::UnityEngine::Rendering::AsyncRequestNativeArrayData;
        }
    }
}
