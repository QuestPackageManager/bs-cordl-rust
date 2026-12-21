use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeUtil")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeUtil", feature = "UnityEngine+Rendering+ProbeVolumeUtil")]
    class ProbeVolumeUtil: __il::Il2CppObject {
        methods {
            static fn BrickSize(minBrickSize: f32, subdivisionLevel: i32) -> f32;
            static fn CellSize(subdivisionLevel: i32) -> i32;
            static fn MaxBrickSize(minBrickSize: f32, maxSubDivision: i32) -> f32;
        }
    }
}
