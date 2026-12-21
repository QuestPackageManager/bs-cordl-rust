use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+TriangulationMode")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "TriangulationMode")]
    enum TriangulationMode: i32 {
        Constrained = 1i32,
        Polygon = 2i32,
        Unconstrained = 0i32,
    }
}
