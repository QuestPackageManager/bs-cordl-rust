use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ray2DExtensions")]
cordl_type! {
    #[il2cpp("", "Ray2DExtensions", feature = "Ray2DExtensions")]
    class Ray2DExtensions: __il::Il2CppObject {
        methods {
            static fn CircleIntersections(ray: crate::UnityEngine::Ray2D, circleCenter: crate::UnityEngine::Vector2, radius: f32, distances: __il::Gc<__il::Il2CppArray<f32>>) -> i32;
        }
    }
}
