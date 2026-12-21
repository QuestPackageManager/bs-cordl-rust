use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+EditorInstanceDataArrays")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "EditorInstanceDataArrays", feature = "UnityEngine+Rendering+EditorInstanceDataArrays")]
    struct EditorInstanceDataArrays, default = zeroed {
        implements {
            crate::UnityEngine::Rendering::IDataArrays,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+EditorInstanceDataArrays+ReadOnly")]
            pub ReadOnly = crate::UnityEngine::Rendering::EditorInstanceDataArrays_ReadOnly;
        }
        methods {
            inst fn Dispose();
            inst fn Grow(newCapacity: i32);
            inst fn Initialize(initCapacity: i32);
            inst fn Remove(index: i32, lastIndex: i32);
            inst fn SetDefault(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+EditorInstanceDataArrays+ReadOnly")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "EditorInstanceDataArrays/ReadOnly", feature = "UnityEngine+Rendering+EditorInstanceDataArrays+ReadOnly")]
    struct EditorInstanceDataArrays_ReadOnly, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn _ctor(instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData>) = ".ctor";
        }
    }
}
