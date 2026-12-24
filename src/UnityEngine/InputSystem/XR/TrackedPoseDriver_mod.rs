use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+TrackedPoseDriver")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "TrackedPoseDriver", feature = "UnityEngine+InputSystem+XR+TrackedPoseDriver")]
    class TrackedPoseDriver: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_TrackingType: crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_TrackingType,
            pub m_UpdateType: crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_UpdateType,
            pub m_IgnoreTrackingState: bool,
            pub m_PositionInput: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_RotationInput: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_TrackingStateInput: crate::UnityEngine::InputSystem::InputActionProperty,
            pub m_CurrentPosition: crate::UnityEngine::Vector3,
            pub m_CurrentRotation: crate::UnityEngine::Quaternion,
            pub m_CurrentTrackingState: crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_TrackingStates,
            pub m_RotationBound: bool,
            pub m_PositionBound: bool,
            pub m_TrackingStateBound: bool,
            pub m_IsFirstUpdate: bool,
            pub m_PositionAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_RotationAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+XR+TrackedPoseDriver+TrackingStates")]
            pub TrackingStates = crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_TrackingStates;
            #[cfg(feature = "UnityEngine+InputSystem+XR+TrackedPoseDriver+TrackingType")]
            pub TrackingType = crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_TrackingType;
            #[cfg(feature = "UnityEngine+InputSystem+XR+TrackedPoseDriver+UpdateType")]
            pub UpdateType = crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_UpdateType;
        }
        methods {
            virtual(6) fn Awake();
            inst fn BindActions();
            inst fn BindPosition();
            inst fn BindRotation();
            inst fn BindTrackingState();
            static fn HasResolvedControl(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool;
            ctor fn New();
            virtual(9) fn OnBeforeRender();
            virtual(7) fn OnDestroy();
            inst fn OnDeviceChanged(inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, inputDeviceChange: crate::UnityEngine::InputSystem::InputDeviceChange);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPositionCanceled(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnPositionPerformed(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnRotationCanceled(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnRotationPerformed(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnTrackingStateCanceled(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnTrackingStatePerformed(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            virtual(8) fn OnUpdate();
            virtual(10) fn PerformUpdate();
            inst fn ReadTrackingState();
            inst fn ReadTrackingStateWithoutTrackingAction();
            static fn RenameAndEnable(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, name: __il::Gc<__il::Il2CppString>);
            inst fn Reset();
            virtual(11) fn SetLocalTransform(newPosition: crate::UnityEngine::Vector3, newRotation: crate::UnityEngine::Quaternion);
            inst fn UnbindActions();
            inst fn UnbindPosition();
            inst fn UnbindRotation();
            inst fn UnbindTrackingState();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UpdateCallback();
            inst fn _ctor() = ".ctor";
            inst fn get_ignoreTrackingState() -> bool;
            inst fn get_positionAction() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_positionInput() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_rotationAction() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_rotationInput() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_trackingStateInput() -> crate::UnityEngine::InputSystem::InputActionProperty;
            inst fn get_trackingType() -> crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_TrackingType;
            inst fn get_updateType() -> crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_UpdateType;
            inst fn set_ignoreTrackingState(value: bool);
            inst fn set_positionAction(value: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn set_positionInput(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_rotationAction(value: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn set_rotationInput(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_trackingStateInput(value: crate::UnityEngine::InputSystem::InputActionProperty);
            inst fn set_trackingType(value: crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_TrackingType);
            inst fn set_updateType(value: crate::UnityEngine::InputSystem::XR::TrackedPoseDriver_UpdateType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+TrackedPoseDriver+TrackingStates")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "TrackedPoseDriver/TrackingStates")]
    enum TrackedPoseDriver_TrackingStates: i32 {
        None = 0i32,
        Position = 1i32,
        Rotation = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+TrackedPoseDriver+TrackingType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "TrackedPoseDriver/TrackingType")]
    enum TrackedPoseDriver_TrackingType: i32 {
        PositionOnly = 2i32,
        RotationAndPosition = 0i32,
        RotationOnly = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+TrackedPoseDriver+UpdateType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "TrackedPoseDriver/UpdateType")]
    enum TrackedPoseDriver_UpdateType: i32 {
        BeforeRender = 2i32,
        Update = 1i32,
        UpdateAndBeforeRender = 0i32,
    }
}
