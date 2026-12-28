use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CollisionFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "CollisionFlags")]
    enum CollisionFlags: i32 {
        None = 0i32,
        CollidedSides = 1i32,
        Above = 2i32,
        Below = 4i32,
        ;
        Sides = CollidedSides,
        CollidedAbove = Above,
        CollidedBelow = Below,
    }
}
