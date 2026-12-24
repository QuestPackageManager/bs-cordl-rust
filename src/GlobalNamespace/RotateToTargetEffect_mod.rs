use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RotateToTargetEffect")]
cordl_type! {
    #[il2cpp("", "RotateToTargetEffect", feature = "RotateToTargetEffect")]
    class RotateToTargetEffect: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _targetLocalEulerAngles: crate::UnityEngine::Vector3,
            pub _hasCapturedStartRotation: bool,
            pub _startRotation: crate::UnityEngine::Quaternion,
            pub _targetRotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn Awake();
            inst fn CaptureStartRotationIfNeeded();
            ctor fn New();
            inst fn Rotate(value: f32);
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
