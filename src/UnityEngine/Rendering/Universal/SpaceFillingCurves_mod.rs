use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+SpaceFillingCurves")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "SpaceFillingCurves", feature = "UnityEngine+Rendering+Universal+SpaceFillingCurves")]
    class SpaceFillingCurves: __il::Il2CppObject {
        methods {
            static fn Compact1By1(x: u32) -> u32;
            static fn DecodeMorton2D(code: u32) -> crate::Unity::Mathematics::uint2;
            static fn EncodeMorton2D(coord: crate::Unity::Mathematics::uint2) -> u32;
            static fn Part1By1(x: u32) -> u32;
        }
    }
}
