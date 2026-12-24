use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MeshFilter")]
cordl_type! {
    #[il2cpp("UnityEngine", "MeshFilter", feature = "UnityEngine+MeshFilter")]
    class MeshFilter: crate::UnityEngine::Component, marker = UnityObject {
        methods {
            inst fn DontStripMeshFilter();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn get_mesh_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_sharedMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn get_sharedMesh_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            static fn set_mesh_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_sharedMesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            static fn set_sharedMesh_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
        }
    }
}
