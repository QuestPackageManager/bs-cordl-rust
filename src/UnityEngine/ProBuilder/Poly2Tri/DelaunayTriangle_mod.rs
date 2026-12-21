use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DelaunayTriangle")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DelaunayTriangle", feature = "UnityEngine+ProBuilder+Poly2Tri+DelaunayTriangle")]
    class DelaunayTriangle: __il::Il2CppObject {
        fields {
            pub Points: crate::UnityEngine::ProBuilder::Poly2Tri::FixedArray3_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>,
            pub Neighbors: crate::UnityEngine::ProBuilder::Poly2Tri::FixedArray3_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>,
            pub EdgeIsConstrained: crate::UnityEngine::ProBuilder::Poly2Tri::FixedBitArray3,
            pub EdgeIsDelaunay: crate::UnityEngine::ProBuilder::Poly2Tri::FixedBitArray3,
            pub _IsInterior_k__BackingField: bool,
        }
        methods {
            inst fn Area() -> f64;
            inst fn Centroid() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            inst fn Contains(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn EdgeIndex(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> i32;
            inst fn GetConstrainedEdgeAcross(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn GetConstrainedEdgeCCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn GetConstrainedEdgeCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn GetDelaunayEdgeAcross(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn GetDelaunayEdgeCCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn GetDelaunayEdgeCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn IndexCCWFrom(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> i32;
            inst fn IndexCWFrom(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> i32;
            inst fn IndexOf(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> i32;
            inst fn Legalize(oPoint: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, nPoint: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn MarkConstrainedEdge_DTSweepConstraint1(edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>) = "MarkConstrainedEdge";
            inst fn MarkConstrainedEdge_TriangulationPoint_TriangulationPoint2(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, q: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) = "MarkConstrainedEdge";
            inst fn MarkConstrainedEdge_i32_0(index: i32) = "MarkConstrainedEdge";
            inst fn MarkEdge_DelaunayTriangle0(triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>) = "MarkEdge";
            inst fn MarkEdge_List_1_1(tList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>>>) = "MarkEdge";
            inst fn MarkNeighborEdges();
            inst fn MarkNeighbor_DelaunayTriangle1(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>) = "MarkNeighbor";
            inst fn MarkNeighbor_TriangulationPoint_TriangulationPoint_DelaunayTriangle0(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>) = "MarkNeighbor";
            inst fn NeighborAcrossFrom(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>;
            inst fn NeighborCCWFrom(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>;
            inst fn NeighborCWFrom(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>;
            ctor fn New(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p3: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn OppositePoint(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            inst fn PointCCWFrom(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            inst fn PointCWFrom(point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            inst fn RotateCW();
            inst fn SetConstrainedEdgeAcross(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ce: bool);
            inst fn SetConstrainedEdgeCCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ce: bool);
            inst fn SetConstrainedEdgeCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ce: bool);
            inst fn SetDelaunayEdgeAcross(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ce: bool);
            inst fn SetDelaunayEdgeCCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ce: bool);
            inst fn SetDelaunayEdgeCW(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ce: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p3: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) = ".ctor";
            inst fn get_IsInterior() -> bool;
            inst fn set_IsInterior(value: bool);
        }
    }
}
