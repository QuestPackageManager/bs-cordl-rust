use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OnCullingCompleteCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OnCullingCompleteCallback", feature = "UnityEngine+Rendering+OnCullingCompleteCallback")]
    class OnCullingCompleteCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(jobHandle: crate::Unity::Jobs::JobHandle, cullingContext: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, cullingOutput: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingOutput>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(cullingContext: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, cullingOutput: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingOutput>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(jobHandle: crate::Unity::Jobs::JobHandle, cullingContext: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, cullingOutput: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingOutput>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
