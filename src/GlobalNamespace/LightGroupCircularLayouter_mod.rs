use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupCircularLayouter")]
cordl_type! {
    #[il2cpp("", "LightGroupCircularLayouter", feature = "LightGroupCircularLayouter")]
    class LightGroupCircularLayouter: crate::GlobalNamespace::LightGroupSubsystem, marker = UnityObject {
        fields {
            pub _radius: f32,
            pub _angle: f32,
            pub _startingAngle: f32,
            pub _rotationDirection: crate::GlobalNamespace::LightGroupCircularLayouter_RotationDirection,
            pub _staticRotation: bool,
            pub _additionalAngle: crate::UnityEngine::Vector3,
        }
        types {
            #[cfg(feature = "LightGroupCircularLayouter+RotationDirection")]
            pub RotationDirection = crate::GlobalNamespace::LightGroupCircularLayouter_RotationDirection;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightGroupCircularLayouter+RotationDirection")]
cordl_type! {
    #[il2cpp("", "LightGroupCircularLayouter/RotationDirection")]
    enum LightGroupCircularLayouter_RotationDirection: i32 {
        Clockwise = 0i32,
        Counterclockwise = 1i32,
    }
}
