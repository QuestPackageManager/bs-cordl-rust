use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+GraphicRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GraphicRaycaster", feature = "UnityEngine+UI+GraphicRaycaster")]
    class GraphicRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        fields {
            pub m_IgnoreReversedGraphics: bool,
            pub m_BlockingObjects: crate::UnityEngine::UI::GraphicRaycaster_BlockingObjects,
            pub m_BlockingMask: crate::UnityEngine::LayerMask,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_RaycastResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>,
        }
        consts {
            kNoEventMaskSet: i32 = -1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UI+GraphicRaycaster+BlockingObjects")]
            pub BlockingObjects = crate::UnityEngine::UI::GraphicRaycaster_BlockingObjects;
        }
        methods {
            ctor fn New();
            static fn Raycast_Canvas_Camera_Vector2_IList_1_List_1_1(canvas: __il::Gc<crate::UnityEngine::Canvas>, eventCamera: __il::Gc<crate::UnityEngine::Camera>, pointerPosition: crate::UnityEngine::Vector2, foundGraphics: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>, results: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Graphic>>>) = "Raycast";
            virtual(17) fn Raycast_PointerEventData_List_1_0(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>) = "Raycast";
            inst fn _ctor() = ".ctor";
            inst fn get_blockingMask() -> crate::UnityEngine::LayerMask;
            inst fn get_blockingObjects() -> crate::UnityEngine::UI::GraphicRaycaster_BlockingObjects;
            inst fn get_canvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_ignoreReversedGraphics() -> bool;
            virtual(21) fn get_renderOrderPriority() -> i32;
            virtual(20) fn get_sortOrderPriority() -> i32;
            inst fn set_blockingMask(value: crate::UnityEngine::LayerMask);
            inst fn set_blockingObjects(value: crate::UnityEngine::UI::GraphicRaycaster_BlockingObjects);
            inst fn set_ignoreReversedGraphics(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+GraphicRaycaster+BlockingObjects")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GraphicRaycaster/BlockingObjects")]
    enum GraphicRaycaster_BlockingObjects: i32 {
        All = 3i32,
        None = 0i32,
        ThreeD = 2i32,
        TwoD = 1i32,
    }
}
