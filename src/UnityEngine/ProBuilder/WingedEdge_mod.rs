use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+WingedEdge")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "WingedEdge", feature = "UnityEngine+ProBuilder+WingedEdge")]
    class WingedEdge: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>,
        }
        fields {
            pub _edge_k__BackingField: crate::UnityEngine::ProBuilder::EdgeLookup,
            pub _face_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Face>,
            pub _next_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>,
            pub _previous_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>,
            pub _opposite_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>,
        }
        methods {
            inst fn Count() -> i32;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_WingedEdge0(other: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>) -> bool = "Equals";
            inst fn GetAdjacentEdgeWithCommonIndex(common: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetSpokes(wings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>>>>;
            static fn GetWingedEdges_IEnumerable_1__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, oneWingPerFace: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>> = "GetWingedEdges";
            static fn GetWingedEdges__cordl_bool0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, oneWingPerFace: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>> = "GetWingedEdges";
            static fn MakeQuad(left: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>, right: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>) -> __il::Gc<__il::Il2CppArray<i32>>;
            ctor fn New();
            static fn SortCommonIndexesByAdjacency(wings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>>, common: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            static fn SortEdgesByAdjacency_Face0(face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>> = "SortEdgesByAdjacency";
            static fn SortEdgesByAdjacency_List_1_1(edges: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>) = "SortEdgesByAdjacency";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_edge() -> crate::UnityEngine::ProBuilder::EdgeLookup;
            inst fn get_face() -> __il::Gc<crate::UnityEngine::ProBuilder::Face>;
            inst fn get_next() -> __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>;
            inst fn get_opposite() -> __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>;
            inst fn get_previous() -> __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>;
            inst fn set_edge(value: crate::UnityEngine::ProBuilder::EdgeLookup);
            inst fn set_face(value: __il::Gc<crate::UnityEngine::ProBuilder::Face>);
            inst fn set_next(value: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>);
            inst fn set_opposite(value: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>);
            inst fn set_previous(value: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>);
        }
    }
}
