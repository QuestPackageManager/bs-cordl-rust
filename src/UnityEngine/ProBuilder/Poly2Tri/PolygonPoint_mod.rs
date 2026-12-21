use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+PolygonPoint")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "PolygonPoint", feature = "UnityEngine+ProBuilder+Poly2Tri+PolygonPoint")]
    class PolygonPoint: crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint {
        fields {
            pub _Next_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>,
            pub _Previous_k__BackingField: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>,
        }
        methods {
            ctor fn New(x: f64, y: f64, index: i32);
            inst fn _ctor(x: f64, y: f64, index: i32) = ".ctor";
            inst fn get_Next() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>;
            inst fn get_Previous() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>;
            inst fn set_Next(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>);
            inst fn set_Previous(value: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::PolygonPoint>);
        }
    }
}
