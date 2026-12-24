use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+VRGraphicRaycaster")]
cordl_type! {
    #[il2cpp("VRUIControls", "VRGraphicRaycaster", feature = "VRUIControls+VRGraphicRaycaster")]
    class VRGraphicRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        fields {
            pub _blockingMask: crate::UnityEngine::LayerMask,
            pub _physicsRaycaster: __il::Gc<crate::VRUIControls::PhysicsRaycasterWithCache>,
            pub _canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub _raycastResults: __il::Gc<crate::System::Collections::Generic::List_1<crate::VRUIControls::VRGraphicRaycaster_VRGraphicRaycastResult>>,
            pub _curvedCanvasSettingsHelper: __il::Gc<crate::HMUI::CurvedCanvasSettingsHelper>,
        }
        consts {
            kPhysics3DRaycastDistance: f32 = 6f32;
        }
        types {
            #[cfg(feature = "VRUIControls+VRGraphicRaycaster+VRGraphicRaycastResult")]
            pub VRGraphicRaycastResult = crate::VRUIControls::VRGraphicRaycaster_VRGraphicRaycastResult;
        }
        methods {
            ctor fn New();
            virtual(5) fn OnEnable();
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            static fn RaycastCanvas(canvas: __il::Gc<crate::UnityEngine::Canvas>, ray: crate::UnityEngine::Ray, hitDistance: f32, curvedUIRadius: f32, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::VRUIControls::VRGraphicRaycaster_VRGraphicRaycastResult>>, worldNormal: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
        }
    }
}
#[cfg(feature = "cordl_class_VRUIControls+VRGraphicRaycaster+VRGraphicRaycastResult")]
cordl_type! {
    #[il2cpp("VRUIControls", "VRGraphicRaycaster/VRGraphicRaycastResult", feature = "VRUIControls+VRGraphicRaycaster+VRGraphicRaycastResult")]
    struct VRGraphicRaycaster_VRGraphicRaycastResult {
        fields {
            pub graphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub distance: f32,
            pub position: crate::UnityEngine::Vector3,
            pub insideRootCanvasPosition: crate::UnityEngine::Vector2,
        }
        methods {
            inst fn _ctor(graphic: __il::Gc<crate::UnityEngine::UI::Graphic>, distance: f32, position: crate::UnityEngine::Vector3, insideRootCanvasPosition: crate::UnityEngine::Vector2) = ".ctor";
        }
    }
}
