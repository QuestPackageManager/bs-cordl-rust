use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SubMeshDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SubMeshDescriptor", feature = "UnityEngine+Rendering+SubMeshDescriptor")]
    struct SubMeshDescriptor {
        fields {
            pub _bounds_k__BackingField: crate::UnityEngine::Bounds,
            pub _topology_k__BackingField: crate::UnityEngine::MeshTopology,
            pub _indexStart_k__BackingField: i32,
            pub _indexCount_k__BackingField: i32,
            pub _baseVertex_k__BackingField: i32,
            pub _firstVertex_k__BackingField: i32,
            pub _vertexCount_k__BackingField: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(indexStart: i32, indexCount: i32, topology: crate::UnityEngine::MeshTopology) = ".ctor";
            inst fn get_baseVertex() -> i32;
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            inst fn get_firstVertex() -> i32;
            inst fn get_indexCount() -> i32;
            inst fn get_indexStart() -> i32;
            inst fn get_topology() -> crate::UnityEngine::MeshTopology;
            inst fn get_vertexCount() -> i32;
            inst fn set_baseVertex(value: i32);
            inst fn set_bounds(value: crate::UnityEngine::Bounds);
            inst fn set_firstVertex(value: i32);
            inst fn set_indexCount(value: i32);
            inst fn set_indexStart(value: i32);
            inst fn set_topology(value: crate::UnityEngine::MeshTopology);
            inst fn set_vertexCount(value: i32);
        }
    }
}
