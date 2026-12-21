use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweep")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweep", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweep")]
    class DTSweep: __il::Il2CppObject {
        consts {
            PI_3div4: f64 = 2.356194490192345f64;
            PI_div2: f64 = 1.5707963267948966f64;
        }
        methods {
            static fn BasinAngle(node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>) -> f64;
            static fn EdgeEvent_DTSweepConstraint_AdvancingFrontNode0(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>) = "EdgeEvent";
            static fn EdgeEvent_TriangulationPoint_TriangulationPoint_DelaunayTriangle_TriangulationPoint1(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, ep: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, eq: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) = "EdgeEvent";
            static fn Fill(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillAdvancingFront(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, n: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillBasin(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillBasinReq(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillLeftAboveEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillLeftBelowEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillLeftConcaveEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillLeftConvexEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillRightAboveEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillRightBelowEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillRightConcaveEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FillRightConvexEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, edge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            static fn FinalizationConvexHull(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>);
            static fn FinalizationPolygon(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>);
            static fn FlipEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, ep: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, eq: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            static fn FlipScanEdgeEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, ep: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, eq: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, flipTriangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            static fn HoleAngle(node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>) -> f64;
            static fn IsEdgeSideOfTriangle(triangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, ep: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, eq: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            static fn IsShallow(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>) -> bool;
            static fn Legalize(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>) -> bool;
            static fn NewFrontTriangle(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, node: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>;
            static fn NextFlipPoint(ep: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, eq: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ot: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, op: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            static fn NextFlipTriangle(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, o: crate::UnityEngine::ProBuilder::Poly2Tri::Orientation, t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, ot: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, op: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>;
            static fn PointEvent(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, point: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>;
            static fn RotateTrianglePair(t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, ot: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>, op: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            static fn SplitEdge(ep: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, eq: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            static fn Sweep(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>);
            static fn Triangulate(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>);
            static fn TurnAdvancingFrontConvex(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>, b: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>, c: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
        }
    }
}
