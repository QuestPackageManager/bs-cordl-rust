use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweepEdgeEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweepEdgeEvent", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweepEdgeEvent")]
    class DTSweepEdgeEvent: __il::Il2CppObject {
        fields {
            pub ConstrainedEdge: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>,
            pub Right: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
