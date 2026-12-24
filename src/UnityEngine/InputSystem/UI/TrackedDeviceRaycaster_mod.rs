use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+TrackedDeviceRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "TrackedDeviceRaycaster", feature = "UnityEngine+InputSystem+UI+TrackedDeviceRaycaster")]
    class TrackedDeviceRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        fields {
            pub m_RaycastResultsCache: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::UI::TrackedDeviceRaycaster_RaycastHitData>>,
            pub m_IgnoreReversedGraphics: bool,
            pub m_CheckFor2DOcclusion: bool,
            pub m_CheckFor3DOcclusion: bool,
            pub m_MaxDistance: f32,
            pub m_BlockingMask: crate::UnityEngine::LayerMask,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+UI+TrackedDeviceRaycaster+RaycastHitData")]
            pub RaycastHitData = crate::UnityEngine::InputSystem::UI::TrackedDeviceRaycaster_RaycastHitData;
        }
        methods {
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn PerformRaycast(eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            static fn RayIntersectsRectTransform(transform: __il::Gc<crate::UnityEngine::RectTransform>, ray: crate::UnityEngine::Ray, worldPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, distance: __il::ByRefMut<f32>) -> bool;
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn SortedRaycastGraphics(canvas: __il::Gc<crate::UnityEngine::Canvas>, ray: crate::UnityEngine::Ray, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::UI::TrackedDeviceRaycaster_RaycastHitData>>);
            inst fn _ctor() = ".ctor";
            inst fn get_blockingMask() -> crate::UnityEngine::LayerMask;
            inst fn get_canvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            inst fn get_checkFor2DOcclusion() -> bool;
            inst fn get_checkFor3DOcclusion() -> bool;
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_ignoreReversedGraphics() -> bool;
            inst fn get_maxDistance() -> f32;
            inst fn set_blockingMask(value: crate::UnityEngine::LayerMask);
            inst fn set_checkFor2DOcclusion(value: bool);
            inst fn set_checkFor3DOcclusion(value: bool);
            inst fn set_ignoreReversedGraphics(value: bool);
            inst fn set_maxDistance(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+TrackedDeviceRaycaster+RaycastHitData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "TrackedDeviceRaycaster/RaycastHitData", feature = "UnityEngine+InputSystem+UI+TrackedDeviceRaycaster+RaycastHitData")]
    struct TrackedDeviceRaycaster_RaycastHitData {
        fields {
            pub _graphic_k__BackingField: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub _worldHitPosition_k__BackingField: crate::UnityEngine::Vector3,
            pub _screenPosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _distance_k__BackingField: f32,
        }
        methods {
            inst fn _ctor(graphic: __il::Gc<crate::UnityEngine::UI::Graphic>, worldHitPosition: crate::UnityEngine::Vector3, screenPosition: crate::UnityEngine::Vector2, distance: f32) = ".ctor";
            inst fn get_distance() -> f32;
            inst fn get_graphic() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            inst fn get_screenPosition() -> crate::UnityEngine::Vector2;
            inst fn get_worldHitPosition() -> crate::UnityEngine::Vector3;
        }
    }
}
