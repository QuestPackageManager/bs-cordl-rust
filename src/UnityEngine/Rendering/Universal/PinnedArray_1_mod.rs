use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PinnedArray_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PinnedArray`1", feature = "UnityEngine+Rendering+Universal+PinnedArray_1")]
    struct PinnedArray_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub managedArray: __il::Gc<__il::Il2CppArray<T>>,
            pub handle: crate::System::Runtime::InteropServices::GCHandle,
            pub nativeArray: crate::Unity::Collections::NativeArray_1<T>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(length: i32) = ".ctor";
            inst fn get_length() -> i32;
        }
    }
}
