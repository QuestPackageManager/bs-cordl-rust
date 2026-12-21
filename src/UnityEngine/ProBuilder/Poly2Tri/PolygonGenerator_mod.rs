use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+PolygonGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "PolygonGenerator", feature = "UnityEngine+ProBuilder+Poly2Tri+PolygonGenerator")]
    class PolygonGenerator: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn RandomCircleSweep(scale: f64, vertexCount: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>;
            static fn RandomCircleSweep2(scale: f64, vertexCount: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>;
            inst fn _ctor() = ".ctor";
        }
    }
}
