use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TypeDispatchData")]
cordl_type! {
    #[il2cpp("UnityEngine", "TypeDispatchData", feature = "UnityEngine+TypeDispatchData")]
    struct TypeDispatchData {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub changed: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>,
            pub changedID: crate::Unity::Collections::NativeArray_1<i32>,
            pub destroyedID: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Dispose();
        }
    }
}
