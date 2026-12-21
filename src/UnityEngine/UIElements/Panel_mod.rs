use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Panel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Panel", feature = "UnityEngine+UIElements+Panel")]
    class Panel: crate::UnityEngine::UIElements::BaseVisualElementPanel {
        fields {
            pub m_RootContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_VisualTreeUpdater: __il::Gc<crate::UnityEngine::UIElements::VisualTreeUpdater>,
            pub m_StylePropertyAnimationSystem: __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>,
            pub m_PanelName: __il::Gc<__il::Il2CppString>,
            pub m_Version: u32,
            pub m_RepaintVersion: u32,
            pub m_HierarchyVersion: u32,
            pub m_LastTickedHierarchyVersion: u32,
            pub m_MarkerPrepareRepaint: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerRender: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerValidateLayout: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerTickScheduledActions: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerTickScheduledActionsPreLayout: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerTickScheduledActionsPostLayout: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerPanelChangeReceiver: crate::Unity::Profiling::ProfilerMarker,
            pub _dispatcher_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>,
            pub _ownerObject_k__BackingField: __il::Gc<crate::UnityEngine::ScriptableObject>,
            pub _contextType_k__BackingField: crate::UnityEngine::UIElements::ContextType,
            pub _saveViewData_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::SavePersistentViewData>,
            pub _getViewDataDictionary_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::GetViewDataDictionary>,
            pub _focusController_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::FocusController>,
            pub _IMGUIEventInterests_k__BackingField: crate::UnityEngine::EventInterests,
            pub m_JustReceivedFocus: bool,
            pub m_PanelChangeReceiver: __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>,
            pub _IMGUIContainersCount_k__BackingField: i32,
            pub _rootIMGUIContainer_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>,
            pub m_Atlas: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>,
            pub m_ValidatingLayout: bool,
        }
        consts {
            k_DefaultPixelsPerUnit: i32 = 100i32;
        }
        methods {
            virtual(32) fn ApplyStyles();
            inst fn Blur();
            inst fn CreateMarkers();
            virtual(24) fn Dispose(disposing: bool);
            inst fn Focus();
            virtual(54) fn GetUpdater(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>;
            static fn LoadResource(pathName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, dpiScaling: f32) -> __il::Gc<crate::UnityEngine::Object>;
            ctor fn New(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, contextType: crate::UnityEngine::UIElements::ContextType, dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            virtual(36) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            static fn PerformPick(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, includeIgnoredElement: bool) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(52) fn Pick(point: crate::UnityEngine::Vector2, pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(53) fn PickAll_Vector2_List_1_1(point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "PickAll";
            static fn PickAll_VisualElement_Vector2_List_1__cordl_bool0(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, includeIgnoredElement: bool) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "PickAll";
            virtual(57) fn Render();
            virtual(25) fn Repaint(e: __il::Gc<crate::UnityEngine::Event>);
            virtual(37) fn SetUpdater(updater: __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>, phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase);
            virtual(27) fn TickSchedulingUpdaters();
            virtual(29) fn UpdateAnimations();
            virtual(30) fn UpdateBindings();
            virtual(31) fn UpdateDataBinding();
            virtual(28) fn UpdateForRepaint();
            inst fn ValidateFocus();
            virtual(26) fn ValidateLayout();
            static fn _Pick_g__PixelOf_98_0(p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2Int = "<Pick>g__PixelOf|98_0";
            inst fn _ctor(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, contextType: crate::UnityEngine::UIElements::ContextType, dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>) = ".ctor";
            virtual(19) fn get_IMGUIContainersCount() -> i32;
            virtual(13) fn get_IMGUIEventInterests() -> crate::UnityEngine::EventInterests;
            static fn get_TimeSinceStartup() -> __il::Gc<crate::UnityEngine::UIElements::TimeMsFunction>;
            virtual(55) fn get_atlas() -> __il::Gc<crate::UnityEngine::UIElements::AtlasBase>;
            virtual(50) fn get_contextType() -> crate::UnityEngine::UIElements::ContextType;
            inst fn get_dispatcher() -> __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>;
            inst fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            virtual(18) fn get_getViewDataDictionary() -> __il::Gc<crate::UnityEngine::UIElements::GetViewDataDictionary>;
            virtual(35) fn get_hierarchyVersion() -> u32;
            static fn get_loadResourceFunc() -> __il::Gc<crate::UnityEngine::UIElements::LoadResourceFunction>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_ownerObject() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            inst fn get_panelChangeReceiver() -> __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>;
            virtual(34) fn get_repaintVersion() -> u32;
            virtual(23) fn get_rootIMGUIContainer() -> __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>;
            virtual(17) fn get_saveViewData() -> __il::Gc<crate::UnityEngine::UIElements::SavePersistentViewData>;
            virtual(48) fn get_styleAnimationSystem() -> __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>;
            virtual(33) fn get_version() -> u32;
            inst fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(20) fn set_IMGUIContainersCount(value: i32);
            virtual(14) fn set_IMGUIEventInterests(value: crate::UnityEngine::EventInterests);
            virtual(56) fn set_atlas(value: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn set_dispatcher(value: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            inst fn set_focusController(value: __il::Gc<crate::UnityEngine::UIElements::FocusController>);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            virtual(16) fn set_ownerObject(value: __il::Gc<crate::UnityEngine::ScriptableObject>);
            inst fn set_panelChangeReceiver(value: __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>);
            virtual(49) fn set_styleAnimationSystem(value: __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>);
        }
    }
}
