use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVirtualKeyboardSampleInputHandler")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboardSampleInputHandler", feature = "OVRVirtualKeyboardSampleInputHandler")]
    class OVRVirtualKeyboardSampleInputHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub OVRVirtualKeyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
            pub raycaster: __il::Gc<crate::GlobalNamespace::OVRRaycaster>,
            pub inputModule: __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule>,
            pub leftLinePointer: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub rightLinePointer: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub interactionDevice_: crate::System::Nullable_1<crate::GlobalNamespace::OVRInput_Controller>,
            pub linePointerInitialWidth_: f32,
        }
        consts {
            COLLISION_BOUNDS_ADDED_BLEED_PERCENT: f32 = 0.1f32;
            LINEPOINTER_THINNING_THRESHOLD: f32 = 0.015f32;
            RAY_MAX_DISTANCE: f32 = 100f32;
            THUMBSTICK_DEADZONE: f32 = 0.2f32;
        }
        methods {
            static fn ApplyDeadzone(value: f32) -> f32;
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateInteractionAnchor();
            inst fn UpdateLineRenderer();
            inst fn UpdateLineRendererFromSource(source: crate::GlobalNamespace::OVRVirtualKeyboard_InputSource);
            inst fn _ctor() = ".ctor";
            inst fn get_AnalogStickX() -> f32;
            inst fn get_AnalogStickY() -> f32;
            inst fn get_InputRayPosition() -> crate::UnityEngine::Vector3;
            inst fn get_InputRayRotation() -> crate::UnityEngine::Quaternion;
        }
    }
}
