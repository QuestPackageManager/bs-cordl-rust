use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweepContext")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweepContext", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweepContext")]
    class DTSweepContext: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext {
        fields {
            pub ALPHA: f32,
            pub Front: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFront>,
            pub _Head_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub _Tail_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub Basin: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepBasin>,
            pub EdgeEvent: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepEdgeEvent>,
            pub _comparator: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepPointComparator>,
        }
        methods {
            inst fn AddNode(node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            virtual(7) fn Clear();
            inst fn CreateAdvancingFront();
            inst fn FinalizeTriangulation();
            inst fn LocateNode(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>;
            inst fn MapTriangleToNodes(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            inst fn MeshClean(triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            inst fn MeshCleanReq(triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            ctor fn New();
            virtual(6) fn NewConstraint(a: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, b: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationConstraint>;
            virtual(5) fn PrepareTriangulation(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable>);
            inst fn RemoveFromList(triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            inst fn RemoveNode(node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Algorithm() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationAlgorithm;
            inst fn get_Head() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            virtual(8) fn get_IsDebugEnabled() -> bool;
            inst fn get_Tail() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            inst fn set_Head(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            virtual(9) fn set_IsDebugEnabled(value: bool);
            inst fn set_Tail(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
        }
    }
}
