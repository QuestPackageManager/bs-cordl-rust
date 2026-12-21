use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+DTSweepBasin")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "DTSweepBasin", feature = "UnityEngine+ProBuilder+Poly2Tri+DTSweepBasin")]
    class DTSweepBasin: __il::Il2CppObject {
        fields {
            pub leftNode: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub bottomNode: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub rightNode: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::AdvancingFrontNode>,
            pub width: f64,
            pub leftHighest: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
