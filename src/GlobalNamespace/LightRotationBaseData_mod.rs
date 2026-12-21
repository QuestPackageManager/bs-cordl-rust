use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationBaseData")]
cordl_type! {
    #[il2cpp("", "LightRotationBaseData", feature = "LightRotationBaseData")]
    class LightRotationBaseData: __il::Il2CppObject {
        fields {
            pub beat: f32,
            pub usePreviousEventRotationValue: bool,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub rotation: f32,
            pub loopsCount: i32,
            pub rotationDirection: crate::GlobalNamespace::LightRotationDirection,
        }
        methods {
            ctor fn New(beat: f32, usePreviousEventRotationValue: bool, easeType: crate::GlobalNamespace::EaseType, rotation: f32, loopsCount: i32, rotationDirection: crate::GlobalNamespace::LightRotationDirection);
            inst fn _ctor(beat: f32, usePreviousEventRotationValue: bool, easeType: crate::GlobalNamespace::EaseType, rotation: f32, loopsCount: i32, rotationDirection: crate::GlobalNamespace::LightRotationDirection) = ".ctor";
        }
    }
}
