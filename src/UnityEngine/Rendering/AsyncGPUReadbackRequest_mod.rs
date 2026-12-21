use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AsyncGPUReadbackRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AsyncGPUReadbackRequest", feature = "UnityEngine+Rendering+AsyncGPUReadbackRequest")]
    struct AsyncGPUReadbackRequest {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Version: i32,
        }
        methods {
            inst fn GetData<T>(layer: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn GetDataRaw(layer: i32) -> crate::System::IntPtr;
            inst fn GetLayerCount() -> i32;
            inst fn GetLayerDataSize() -> i32;
            inst fn HasError() -> bool;
            static fn InvokeCallback(callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>>, obj: crate::UnityEngine::Rendering::AsyncGPUReadbackRequest);
            inst fn IsDone() -> bool;
            inst fn SetScriptingCallback(callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>>);
            inst fn WaitForCompletion();
            inst fn get_done() -> bool;
            inst fn get_hasError() -> bool;
            inst fn get_layerCount() -> i32;
            inst fn get_layerDataSize() -> i32;
        }
    }
}
