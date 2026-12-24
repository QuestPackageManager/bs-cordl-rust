use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHeadsetEmulator")]
cordl_type! {
    #[il2cpp("", "OVRHeadsetEmulator", feature = "OVRHeadsetEmulator")]
    class OVRHeadsetEmulator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub opMode: crate::GlobalNamespace::OVRHeadsetEmulator_OpMode,
            pub resetHmdPoseOnRelease: bool,
            pub resetHmdPoseByMiddleMouseButton: bool,
            pub activateKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::KeyCode>>,
            pub activateKeyBindings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub pitchKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::KeyCode>>,
            pub pitchKeyBindings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub activateKeyActions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>,
            pub pitchKeyActions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>,
            pub middleMouseButtonAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseScrollAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseMoveAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub manager: __il::Gc<crate::GlobalNamespace::OVRManager>,
            pub lastFrameEmulationActivated: bool,
            pub recordedHeadPoseRelativeOffsetTranslation: crate::UnityEngine::Vector3,
            pub recordedHeadPoseRelativeOffsetRotation: crate::UnityEngine::Vector3,
            pub hasSentEvent: bool,
            pub emulatorHasInitialized: bool,
            pub previousCursorLockMode: crate::UnityEngine::CursorLockMode,
        }
        consts {
            MAX_ROLL: f32 = 85f32;
            MOUSE_SCALE_HEIGHT: f32 = 1f32;
            MOUSE_SCALE_X: f32 = -2f32;
            MOUSE_SCALE_X_PITCH: f32 = -2f32;
            MOUSE_SCALE_Y: f32 = 2f32;
        }
        types {
            #[cfg(feature = "OVRHeadsetEmulator+OpMode")]
            pub OpMode = crate::GlobalNamespace::OVRHeadsetEmulator_OpMode;
        }
        methods {
            inst fn IsEmulationActivated() -> bool;
            inst fn IsTweakingPitch() -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRHeadsetEmulator+OpMode")]
cordl_type! {
    #[il2cpp("", "OVRHeadsetEmulator/OpMode")]
    enum OVRHeadsetEmulator_OpMode: i32 {
        AlwaysOn = 2i32,
        EditorOnly = 1i32,
        Off = 0i32,
    }
}
