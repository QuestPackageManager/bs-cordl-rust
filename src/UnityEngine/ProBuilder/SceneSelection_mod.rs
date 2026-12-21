use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SceneSelection")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SceneSelection", feature = "UnityEngine+ProBuilder+SceneSelection")]
    class SceneSelection: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>>,
        }
        fields {
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
            pub m_Vertices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_Edges: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>,
            pub m_Faces: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>,
            pub vertex: i32,
            pub edge: crate::UnityEngine::ProBuilder::Edge,
            pub face: __il::Gc<crate::UnityEngine::ProBuilder::Face>,
        }
        methods {
            inst fn Clear();
            inst fn CopyTo(dst: __il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SceneSelection0(other: __il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            ctor fn New_ProBuilderMesh_Edge2(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge);
            ctor fn New_ProBuilderMesh_Face3(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>);
            ctor fn New_ProBuilderMesh_List_1_4(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, vertexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            ctor fn New_ProBuilderMesh_List_1_5(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>);
            ctor fn New_ProBuilderMesh_List_1_6(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            ctor fn New_ProBuilderMesh_i32_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, vertex: i32);
            inst fn SetSingleEdge(edge: crate::UnityEngine::ProBuilder::Edge);
            inst fn SetSingleFace(face: __il::Gc<crate::UnityEngine::ProBuilder::Face>);
            inst fn SetSingleVertex(vertex: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) = ".ctor";
            inst fn _ctor_ProBuilderMesh_Edge2(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edge: crate::UnityEngine::ProBuilder::Edge) = ".ctor";
            inst fn _ctor_ProBuilderMesh_Face3(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) = ".ctor";
            inst fn _ctor_ProBuilderMesh_List_1_4(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, vertexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = ".ctor";
            inst fn _ctor_ProBuilderMesh_List_1_5(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, edges: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>) = ".ctor";
            inst fn _ctor_ProBuilderMesh_List_1_6(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) = ".ctor";
            inst fn _ctor_ProBuilderMesh_i32_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, vertex: i32) = ".ctor";
            inst fn get_edges() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>;
            inst fn get_faces() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            inst fn get_vertexes() -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            static fn op_Equality(left: __il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>, right: __il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>, right: __il::Gc<crate::UnityEngine::ProBuilder::SceneSelection>) -> bool;
            inst fn set_edges(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>);
            inst fn set_faces(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            inst fn set_vertexes(value: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
        }
    }
}
