use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Cursor")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Cursor", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Cursor")]
    class Cursor: crate::GlobalNamespace::OVRCursor, marker = UnityObject {
        fields {
            pub _forward: crate::UnityEngine::Vector3,
            pub _endPoint: crate::UnityEngine::Vector3,
            pub _normal: crate::UnityEngine::Vector3,
            pub _hit: bool,
            pub _pressState: crate::UnityEngine::EventSystems::PointerEventData_FramePressState,
            pub _canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub _GameObject_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _Transform_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
        }
        consts {
            _pressedScale: f32 = 0.8f32;
            _releasedScale: f32 = 1f32;
        }
        methods {
            inst fn Attach(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Panel>);
            inst fn Awake();
            inst fn LateUpdate();
            ctor fn New();
            inst fn SetClickState(state: crate::UnityEngine::EventSystems::PointerEventData_FramePressState);
            virtual(4) fn SetCursorRay(t: __il::Gc<crate::UnityEngine::Transform>);
            virtual(5) fn SetCursorStartDest(start: crate::UnityEngine::Vector3, dest: crate::UnityEngine::Vector3, normal: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            inst fn get_GameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_Transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_GameObject(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_Transform(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
