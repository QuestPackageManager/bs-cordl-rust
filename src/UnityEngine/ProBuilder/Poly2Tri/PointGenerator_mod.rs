use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+PointGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "PointGenerator", feature = "UnityEngine+ProBuilder+Poly2Tri+PointGenerator")]
    class PointGenerator: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn UniformDistribution(n: i32, scale: f64) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>;
            static fn UniformGrid(n: i32, scale: f64) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
