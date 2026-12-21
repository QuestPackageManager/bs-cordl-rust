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
            pub m_MarkerBeforeUpdate: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerUpdate: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerRender: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerLayout: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerBindings: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerDataBinding: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerAnimations: crate::Unity::Profiling::ProfilerMarker,
            pub m_MarkerPanelChangeReceiver: crate::Unity::Profiling::ProfilerMarker,
            pub _dispatcher_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>,
            pub m_Scheduler: __il::Gc<crate::UnityEngine::UIElements::TimerEventScheduler>,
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
            virtual(28) fn ApplyStyles();
            inst fn Blur();
            inst fn CreateMarkers();
            static fn DefaultTimeSinceStartupMs() -> i64;
            virtual(22) fn Dispose(disposing: bool);
            inst fn Focus();
            virtual(50) fn GetUpdater(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>;
            static fn LoadResource(pathName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, dpiScaling: f32) -> __il::Gc<crate::UnityEngine::Object>;
            ctor fn New(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, contextType: crate::UnityEngine::UIElements::ContextType, dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            virtual(32) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            static fn PerformPick(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, includeIgnoredElement: bool) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(48) fn Pick(point: crate::UnityEngine::Vector2) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(49) fn PickAll_Vector2_List_1_1(point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "PickAll";
            static fn PickAll_VisualElement_Vector2_List_1__cordl_bool0(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, includeIgnoredElement: bool) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "PickAll";
            virtual(53) fn Render();
            virtual(23) fn Repaint(e: __il::Gc<crate::UnityEngine::Event>);
            virtual(33) fn SetUpdater(updater: __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>, phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase);
            static fn TimeSinceStartupMs() -> i64;
            virtual(26) fn UpdateAnimations();
            virtual(27) fn UpdateBindings();
            inst fn UpdateForRepaint();
            virtual(24) fn ValidateFocus();
            virtual(25) fn ValidateLayout();
            static fn _Pick_g__PixelOf_105_0(p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2Int = "<Pick>g__PixelOf|105_0";
            inst fn _ctor(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, contextType: crate::UnityEngine::UIElements::ContextType, dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>) = ".ctor";
            virtual(54) fn get_HyperlinkColor() -> crate::UnityEngine::Color;
            virtual(17) fn get_IMGUIContainersCount() -> i32;
            virtual(11) fn get_IMGUIEventInterests() -> crate::UnityEngine::EventInterests;
            static fn get_TimeSinceStartup() -> __il::Gc<crate::UnityEngine::UIElements::TimeMsFunction>;
            virtual(51) fn get_atlas() -> __il::Gc<crate::UnityEngine::UIElements::AtlasBase>;
            virtual(47) fn get_contextType() -> crate::UnityEngine::UIElements::ContextType;
            inst fn get_dispatcher() -> __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>;
            inst fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            virtual(16) fn get_getViewDataDictionary() -> __il::Gc<crate::UnityEngine::UIElements::GetViewDataDictionary>;
            virtual(31) fn get_hierarchyVersion() -> u32;
            static fn get_loadResourceFunc() -> __il::Gc<crate::UnityEngine::UIElements::LoadResourceFunction>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn get_ownerObject() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            inst fn get_panelChangeReceiver() -> __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>;
            virtual(21) fn get_rootIMGUIContainer() -> __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>;
            virtual(15) fn get_saveViewData() -> __il::Gc<crate::UnityEngine::UIElements::SavePersistentViewData>;
            virtual(44) fn get_scheduler() -> __il::Gc<crate::UnityEngine::UIElements::IScheduler>;
            virtual(45) fn get_styleAnimationSystem() -> __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>;
            inst fn get_timerEventScheduler() -> __il::Gc<crate::UnityEngine::UIElements::TimerEventScheduler>;
            virtual(30) fn get_version() -> u32;
            inst fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(18) fn set_IMGUIContainersCount(value: i32);
            virtual(12) fn set_IMGUIEventInterests(value: crate::UnityEngine::EventInterests);
            virtual(52) fn set_atlas(value: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn set_dispatcher(value: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            inst fn set_focusController(value: __il::Gc<crate::UnityEngine::UIElements::FocusController>);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            virtual(14) fn set_ownerObject(value: __il::Gc<crate::UnityEngine::ScriptableObject>);
            inst fn set_panelChangeReceiver(value: __il::Gc<crate::UnityEngine::UIElements::IDebugPanelChangeReceiver>);
            virtual(46) fn set_styleAnimationSystem(value: __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>);
        }
    }
}
