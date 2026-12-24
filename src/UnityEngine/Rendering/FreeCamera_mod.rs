use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FreeCamera")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FreeCamera", feature = "UnityEngine+Rendering+FreeCamera")]
    class FreeCamera: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_LookSpeedController: f32,
            pub m_LookSpeedMouse: f32,
            pub m_MoveSpeed: f32,
            pub m_MoveSpeedIncrement: f32,
            pub m_Turbo: f32,
            pub lookAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub moveAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub speedAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub yMoveAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub inputRotateAxisX: f32,
            pub inputRotateAxisY: f32,
            pub inputChangeSpeed: f32,
            pub inputVertical: f32,
            pub inputHorizontal: f32,
            pub inputYAxis: f32,
            pub leftShiftBoost: bool,
            pub leftShift: bool,
            pub fire1: bool,
        }
        consts {
            k_MouseSensitivityMultiplier: f32 = 0.01f32;
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn RegisterInputs();
            inst fn Update();
            inst fn UpdateInputs();
            inst fn _ctor() = ".ctor";
        }
    }
}
