use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemSortMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemSortMode")]
    enum ParticleSystemSortMode: i32 {
        Depth = 4i32,
        DepthReverse = 6i32,
        Distance = 1i32,
        DistanceReverse = 5i32,
        None = 0i32,
        OldestInFront = 2i32,
        YoungestInFront = 3i32,
    }
}
