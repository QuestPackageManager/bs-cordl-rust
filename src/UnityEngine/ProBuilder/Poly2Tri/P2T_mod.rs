use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+P2T")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "P2T", feature = "UnityEngine+ProBuilder+Poly2Tri+P2T")]
    class P2T: __il::Il2CppObject {
        methods {
            static fn CreateContext(algorithm: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationAlgorithm) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>;
            static fn Triangulate_ConstrainedPointSet2(cps: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::ConstrainedPointSet>) = "Triangulate";
            static fn Triangulate_PointSet3(ps: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PointSet>) = "Triangulate";
            static fn Triangulate_Polygon1(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>) = "Triangulate";
            static fn Triangulate_PolygonSet0(ps: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonSet>) = "Triangulate";
            static fn Triangulate_TriangulationAlgorithm_Triangulatable4(algorithm: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationAlgorithm, t: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Triangulatable>) = "Triangulate";
            static fn Triangulate_TriangulationContext5(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>) = "Triangulate";
            static fn Warmup();
        }
    }
}
