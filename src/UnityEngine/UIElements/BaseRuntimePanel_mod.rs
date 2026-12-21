use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseRuntimePanel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseRuntimePanel", feature = "UnityEngine+UIElements+BaseRuntimePanel")]
    class BaseRuntimePanel: crate::UnityEngine::UIElements::Panel {
        fields {
            pub m_SelectableGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_RuntimePanelCreationIndex: i32,
            pub m_SortingPriority: f32,
            pub resolvedSortingIndex: i32,
            pub destroyed: __il::Gc<crate::System::Action>,
            pub drawsInCamerasChanged: __il::Gc<crate::System::Action>,
            pub m_DrawsInCameras: bool,
            pub m_PixelsPerUnit: f32,
            pub targetTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub worldSpaceLayer: i32,
            pub _targetDisplay_k__BackingField: i32,
            pub m_ScreenToPanelSpace: __il::Gc<crate::System::Func_2<crate::UnityEngine::Vector2, crate::UnityEngine::Vector2>>,
        }
        methods {
            inst fn AssignPanelToComponents(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            virtual(22) fn Dispose(disposing: bool);
            inst fn InvokeDrawsInCamerasChanged();
            ctor fn New(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            inst fn PointerEntersPanel(pointerId: i32, position: crate::UnityEngine::Vector2);
            inst fn PointerLeavesPanel(pointerId: i32, position: crate::UnityEngine::Vector2);
            virtual(53) fn Render();
            inst fn ScreenToPanel_Vector2_0(screen: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "ScreenToPanel";
            inst fn ScreenToPanel_Vector2_ByRefMut_ByRefMut__cordl_bool1(screenPosition: crate::UnityEngine::Vector2, screenDelta: crate::UnityEngine::Vector2, panelPosition: __il::ByRefMut<crate::UnityEngine::Vector2>, panelDelta: __il::ByRefMut<crate::UnityEngine::Vector2>, allowOutside: bool) -> bool = "ScreenToPanel";
            virtual(57) fn Update();
            inst fn _ctor(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>) = ".ctor";
            inst fn add_destroyed(value: __il::Gc<crate::System::Action>);
            inst fn add_drawsInCamerasChanged(value: __il::Gc<crate::System::Action>);
            static fn getScreenRenderingHeight(display: i32) -> i32;
            static fn getScreenRenderingWidth(display: i32) -> i32;
            inst fn get_drawsInCameras() -> bool;
            inst fn get_pixelsPerUnit() -> f32;
            inst fn get_screenRenderingHeight() -> i32;
            inst fn get_screenRenderingWidth() -> i32;
            inst fn get_screenToPanelSpace() -> __il::Gc<crate::System::Func_2<crate::UnityEngine::Vector2, crate::UnityEngine::Vector2>>;
            inst fn get_selectableGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_sortingPriority() -> f32;
            inst fn get_targetDisplay() -> i32;
            inst fn remove_destroyed(value: __il::Gc<crate::System::Action>);
            inst fn remove_drawsInCamerasChanged(value: __il::Gc<crate::System::Action>);
            inst fn set_drawsInCameras(value: bool);
            inst fn set_pixelsPerUnit(value: f32);
            inst fn set_screenToPanelSpace(value: __il::Gc<crate::System::Func_2<crate::UnityEngine::Vector2, crate::UnityEngine::Vector2>>);
            inst fn set_selectableGameObject(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_sortingPriority(value: f32);
            inst fn set_targetDisplay(value: i32);
        }
    }
}
