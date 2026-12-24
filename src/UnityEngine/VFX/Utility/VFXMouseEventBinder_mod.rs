use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXMouseEventBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXMouseEventBinder", feature = "UnityEngine+VFX+Utility+VFXMouseEventBinder")]
    class VFXMouseEventBinder: crate::UnityEngine::VFX::Utility::VFXEventBinderBase, marker = UnityObject {
        fields {
            pub activation: crate::UnityEngine::VFX::Utility::VFXMouseEventBinder_Activation,
            pub position: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub RaycastMousePosition: bool,
            pub mouseDown: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseUp: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseDragStart: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseDragStop: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseEnter: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub mouseOver: bool,
            pub drag: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXMouseEventBinder+Activation")]
            pub Activation = crate::UnityEngine::VFX::Utility::VFXMouseEventBinder_Activation;
        }
        methods {
            inst fn Awake();
            inst fn DoOnMouseDown();
            inst fn DoOnMouseDrag();
            inst fn DoOnMouseEnter();
            inst fn DoOnMouseExit();
            inst fn DoOnMouseOver();
            inst fn DoOnMouseUp();
            static fn GetMousePosition() -> crate::UnityEngine::Vector2;
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn RayCastAndTriggerEvent(trigger: __il::Gc<crate::System::Action>);
            inst fn RayCastDrag();
            inst fn RaycastMainCamera();
            virtual(5) fn SetEventAttribute(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _Awake_b__12_0(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext) = "<Awake>b__12_0";
            inst fn _Awake_b__12_1(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext) = "<Awake>b__12_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXMouseEventBinder+Activation")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXMouseEventBinder/Activation")]
    enum VFXMouseEventBinder_Activation: i32 {
        OnMouseDown = 1i32,
        OnMouseDrag = 5i32,
        OnMouseEnter = 2i32,
        OnMouseExit = 3i32,
        OnMouseOver = 4i32,
        OnMouseUp = 0i32,
    }
}
