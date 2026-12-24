use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+NativeArrayExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "NativeArrayExtensions", feature = "UnityEngine+Rendering+Universal+NativeArrayExtensions")]
    class NativeArrayExtensions: __il::Il2CppObject {
        methods {
            static fn UnsafeElementAt<T>(array: crate::Unity::Collections::NativeArray_1<T>, index: i32) -> T as __il::ByRefMut<T>;
            static fn UnsafeElementAtMutable<T>(array: crate::Unity::Collections::NativeArray_1<T>, index: i32) -> T as __il::ByRefMut<T>;
        }
    }
}
