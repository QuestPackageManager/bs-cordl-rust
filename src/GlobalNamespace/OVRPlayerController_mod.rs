use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPlayerController")]
cordl_type! {
    #[il2cpp("", "OVRPlayerController", feature = "OVRPlayerController")]
    class OVRPlayerController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub Acceleration: f32,
            pub Damping: f32,
            pub BackAndSideDampen: f32,
            pub JumpForce: f32,
            pub RotationAmount: f32,
            pub RotationRatchet: f32,
            pub SnapRotation: bool,
            pub RotateAroundGuardianCenter: bool,
            pub FixedSpeedSteps: i32,
            pub HmdResetsY: bool,
            pub HmdRotatesY: bool,
            pub GravityModifier: f32,
            pub useProfileData: bool,
            pub CameraHeight: f32,
            pub TransformUpdated: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Transform>>>,
            pub Teleported: bool,
            pub CameraUpdated: __il::Gc<crate::System::Action>,
            pub PreCharacterMove: __il::Gc<crate::System::Action>,
            pub EnableLinearMovement: bool,
            pub EnableRotation: bool,
            pub RotationEitherThumbstick: bool,
            pub Controller: __il::Gc<crate::UnityEngine::CharacterController>,
            pub CameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub MoveScale: f32,
            pub MoveThrottle: crate::UnityEngine::Vector3,
            pub FallSpeed: f32,
            pub InitialPose: crate::System::Nullable_1<crate::GlobalNamespace::OVRPose>,
            pub _InitialYRotation_k__BackingField: f32,
            pub MoveScaleMultiplier: f32,
            pub RotationScaleMultiplier: f32,
            pub SkipMouseRotation: bool,
            pub HaltUpdateMovement: bool,
            pub prevHatLeft: bool,
            pub prevHatRight: bool,
            pub SimulationRate: f32,
            pub buttonRotation: f32,
            pub ReadyToSnapTurn: bool,
            pub playerControllerEnabled: bool,
            pub moveForwardAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub moveLeftAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub moveRightAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub moveBackAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub runAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
        }
        methods {
            inst fn Awake();
            inst fn GetHaltUpdateMovement(haltUpdateMovement: __il::ByRefMut<bool>);
            inst fn GetMoveScaleMultiplier(moveScaleMultiplier: __il::ByRefMut<f32>);
            inst fn GetRotationScaleMultiplier(rotationScaleMultiplier: __il::ByRefMut<f32>);
            inst fn GetSkipMouseRotation(skipMouseRotation: __il::ByRefMut<bool>);
            inst fn Jump() -> bool;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResetOrientation();
            inst fn SetHaltUpdateMovement(haltUpdateMovement: bool);
            inst fn SetMoveScaleMultiplier(moveScaleMultiplier: f32);
            inst fn SetRotationScaleMultiplier(rotationScaleMultiplier: f32);
            inst fn SetSkipMouseRotation(skipMouseRotation: bool);
            inst fn Start();
            inst fn Stop();
            inst fn Update();
            virtual(4) fn UpdateController();
            virtual(5) fn UpdateMovement();
            inst fn UpdateTransform(rig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>);
            inst fn _ctor() = ".ctor";
            inst fn add_CameraUpdated(value: __il::Gc<crate::System::Action>);
            inst fn add_PreCharacterMove(value: __il::Gc<crate::System::Action>);
            inst fn add_TransformUpdated(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Transform>>>);
            inst fn get_InitialYRotation() -> f32;
            inst fn remove_CameraUpdated(value: __il::Gc<crate::System::Action>);
            inst fn remove_PreCharacterMove(value: __il::Gc<crate::System::Action>);
            inst fn remove_TransformUpdated(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Transform>>>);
            inst fn set_InitialYRotation(value: f32);
        }
    }
}
