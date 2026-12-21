use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweepConstraint")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweepConstraint", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweepConstraint")]
    class DTSweepConstraint: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationConstraint {
        methods {
            ctor fn New(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn _ctor(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) = ".ctor";
        }
    }
}
