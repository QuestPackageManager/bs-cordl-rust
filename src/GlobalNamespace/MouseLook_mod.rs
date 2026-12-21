use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MouseLook")]
cordl_type! {
    #[il2cpp("", "MouseLook", feature = "MouseLook")]
    class MouseLook: __il::Il2CppObject {
        fields {
            pub _xSensitivity: f32,
            pub _ySensitivity: f32,
            pub _clampVerticalRotation: bool,
            pub _minimumX: f32,
            pub _maximumX: f32,
            pub _smooth: bool,
            pub _smoothTime: f32,
            pub _lockCursor: bool,
            pub _characterTargetRot: crate::UnityEngine::Quaternion,
            pub _cameraTargetRot: crate::UnityEngine::Quaternion,
            pub _cursorIsLocked: bool,
        }
        methods {
            inst fn ClampRotationAroundXAxis(q: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            inst fn GetCurrentXRotation() -> f32;
            inst fn GetCurrentYRotation() -> f32;
            inst fn Init(character: __il::Gc<crate::UnityEngine::Transform>);
            inst fn InternalLockUpdate();
            inst fn LookRotation(character: __il::Gc<crate::UnityEngine::Transform>, camera: __il::Gc<crate::UnityEngine::Transform>);
            ctor fn New();
            inst fn SetCursorLock(value: bool);
            inst fn SetRotations(characterRotation: crate::UnityEngine::Quaternion, cameraRotation: crate::UnityEngine::Quaternion);
            inst fn UpdateCursorLock();
            inst fn UpdateRotation(character: __il::Gc<crate::UnityEngine::Transform>, camera: __il::Gc<crate::UnityEngine::Transform>);
            inst fn _ctor() = ".ctor";
        }
    }
}
