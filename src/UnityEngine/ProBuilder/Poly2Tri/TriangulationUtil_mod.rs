use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+TriangulationUtil")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "TriangulationUtil", feature = "UnityEngine+ProBuilder+Poly2Tri+TriangulationUtil")]
    class TriangulationUtil: __il::Il2CppObject {
        methods {
            static fn InScanArea(pa: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pb: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pc: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pd: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            ctor fn New();
            static fn Orient2d(pa: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pb: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pc: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> crate::UnityEngine::ProBuilder::Poly2Tri::Orientation;
            static fn SmartIncircle(pa: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pb: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pc: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, pd: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
