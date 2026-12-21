use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweepDebugContext")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweepDebugContext", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweepDebugContext")]
    class DTSweepDebugContext: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationDebugContext {
        fields {
            pub _primaryTriangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>,
            pub _secondaryTriangle: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>,
            pub _activePoint: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>,
            pub _activeNode: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub _activeConstraint: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>,
        }
        methods {
            virtual(4) fn Clear();
            ctor fn New(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>);
            inst fn _ctor(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepContext>) = ".ctor";
            inst fn get_ActiveConstraint() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>;
            inst fn get_ActiveNode() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>;
            inst fn get_ActivePoint() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>;
            inst fn get_IsDebugContext() -> bool;
            inst fn get_PrimaryTriangle() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>;
            inst fn get_SecondaryTriangle() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>;
            inst fn set_ActiveConstraint(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>);
            inst fn set_ActiveNode(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>);
            inst fn set_ActivePoint(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>);
            inst fn set_PrimaryTriangle(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
            inst fn set_SecondaryTriangle(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DelaunayTriangle>);
        }
    }
}
