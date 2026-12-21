use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweepPointComparator")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweepPointComparator", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweepPointComparator")]
    class DTSweepPointComparator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>,
        }
        methods {
            inst fn Compare(p1: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>, p2: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
