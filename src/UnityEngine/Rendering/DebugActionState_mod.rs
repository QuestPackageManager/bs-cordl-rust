use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugActionState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugActionState", feature = "UnityEngine+Rendering+DebugActionState")]
    class DebugActionState: __il::Il2CppObject {
        fields {
            pub m_Type: crate::UnityEngine::Rendering::DebugActionState_DebugActionKeyType,
            pub inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_TriggerPressedUp: __il::Gc<__il::Il2CppArray<bool>>,
            pub m_Timer: f32,
            pub _runningAction_k__BackingField: bool,
            pub _actionState_k__BackingField: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugActionState+DebugActionKeyType")]
            pub DebugActionKeyType = crate::UnityEngine::Rendering::DebugActionState_DebugActionKeyType;
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn Trigger(triggerCount: i32, state: f32);
            inst fn TriggerWithButton(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, state: f32);
            inst fn Update(desc: __il::Gc<crate::UnityEngine::Rendering::DebugActionDesc>);
            inst fn _ctor() = ".ctor";
            inst fn get_actionState() -> f32;
            inst fn get_runningAction() -> bool;
            inst fn set_actionState(value: f32);
            inst fn set_runningAction(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugActionState+DebugActionKeyType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugActionState/DebugActionKeyType")]
    enum DebugActionState_DebugActionKeyType: i32 {
        Axis = 1i32,
        Button = 0i32,
        Key = 2i32,
    }
}
