use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderMeshConstructor")]
cordl_type! {
    #[il2cpp("", "SliderMeshConstructor", feature = "SliderMeshConstructor")]
    class SliderMeshConstructor: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub reusableVerts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub reusableUvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub reusableNormals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub reusableTriangles: __il::Gc<__il::Il2CppArray<i32>>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            inst fn CreateMeshIfNonExisting();
            inst fn CreateSliderMesh(path: __il::Gc<crate::GlobalNamespace::VertexPath>, zDistanceBetweenNotes: f32);
            virtual(4) fn CreateSliderMeshInternal(path: __il::Gc<crate::GlobalNamespace::VertexPath>, zDistanceBetweenNotes: f32, bounds: __il::ByRefMut<crate::UnityEngine::Bounds>);
            virtual(6) fn GetTrianglesCount(path: __il::Gc<crate::GlobalNamespace::VertexPath>) -> i32;
            virtual(5) fn GetVertexCount(path: __il::Gc<crate::GlobalNamespace::VertexPath>) -> i32;
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
        }
    }
}
