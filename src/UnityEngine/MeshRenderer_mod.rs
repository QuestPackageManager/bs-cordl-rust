use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MeshRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "MeshRenderer", feature = "UnityEngine+MeshRenderer")]
    class MeshRenderer: crate::UnityEngine::Renderer {
        methods {
            inst fn DontStripMeshRenderer();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_additionalVertexStreams() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn get_additionalVertexStreams_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_enlightenVertexStream() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn get_enlightenVertexStream_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_subMeshStartIndex() -> i32;
            static fn get_subMeshStartIndex_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_additionalVertexStreams(value: __il::Gc<crate::UnityEngine::Mesh>);
            static fn set_additionalVertexStreams_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_enlightenVertexStream(value: __il::Gc<crate::UnityEngine::Mesh>);
            static fn set_enlightenVertexStream_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
        }
    }
}
