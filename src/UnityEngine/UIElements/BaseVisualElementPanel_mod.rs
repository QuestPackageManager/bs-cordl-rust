use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVisualElementPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVisualElementPanel", feature = "UnityEngine+UIElements+BaseVisualElementPanel")]
    class BaseVisualElementPanel: __il::Il2CppObject, contract = BaseVisualElementPanel_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::UIElements::IGroupBox,
            crate::UnityEngine::UIElements::IPanel,
        }
        fields {
            pub panelDisposed: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>,
            pub m_UIElementsBridge: __il::Gc<crate::UnityEngine::UIElements::UIElementsBridge>,
            pub m_Scale: f32,
            pub layoutConfig: crate::UnityEngine::UIElements::Layout::LayoutConfig,
            pub m_PixelsPerPoint: f32,
            pub _referenceSpritePixelsPerUnit_k__BackingField: f32,
            pub _clearSettings_k__BackingField: crate::UnityEngine::UIElements::PanelClearSettings,
            pub panelRenderer: __il::Gc<crate::UnityEngine::UIElements::IPanelRenderer>,
            pub _duringLayoutPhase_k__BackingField: bool,
            pub _repaintData_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::RepaintData>,
            pub _cursorManager_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ICursorManager>,
            pub _contextualMenuManager_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>,
            pub _dataBindingManager_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>,
            pub m_Scheduler: __il::Gc<crate::UnityEngine::UIElements::TimerEventScheduler>,
            pub m_TimeSinceStartupFunc: __il::Gc<crate::UnityEngine::UIElements::TimeFunction>,
            pub _disposed_k__BackingField: bool,
            pub m_TopElementUnderPointers: __il::Gc<crate::UnityEngine::UIElements::ElementUnderPointer>,
            pub isFlatChanged: __il::Gc<crate::System::Action>,
            pub m_IsFlat: bool,
            pub atlasChanged: __il::Gc<crate::System::Action>,
            pub hierarchyChanged: __il::Gc<crate::UnityEngine::UIElements::HierarchyEvent>,
            pub beforeUpdate: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::IPanel>>>,
            pub textElementRegistry: __il::Gc<crate::System::Lazy_1<__il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::TextElement>>>>>,
            pub CreateMenuFunctor: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::AbstractGenericMenu>>>,
        }
        methods {
            abstract(32) fn ApplyStyles();
            inst fn ClearCachedElementUnderPointer(pointerId: i32, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn CommitElementUnderPointers() -> bool;
            inst fn CreateMenu() -> __il::Gc<crate::UnityEngine::UIElements::AbstractGenericMenu>;
            static fn DefaultTimeSinceStartup() -> f64;
            inst fn Dispose_0() = "Dispose";
            virtual(24) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn GetTopElementUnderPointer(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            abstract(54) fn GetUpdater(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>;
            inst fn InvokeAtlasChanged();
            inst fn InvokeBeforeUpdate();
            inst fn InvokeHierarchyChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeType: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            ctor fn New();
            abstract(36) fn OnVersionChanged(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeTypeFlag: crate::UnityEngine::UIElements::VersionChangeType);
            abstract(53) fn PickAll(point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn Pick_Vector2_0(point: crate::UnityEngine::Vector2) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Pick";
            abstract(52) fn Pick_i32_1(point: crate::UnityEngine::Vector2, pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Pick";
            inst fn RecomputeTopElementUnderPointer(pointerId: i32, pointerPos: crate::UnityEngine::Vector2, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn RemoveElementFromPointerCache(e: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(57) fn Render();
            abstract(25) fn Repaint(e: __il::Gc<crate::UnityEngine::Event>);
            inst fn SendEvent(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn SetSpecializedHierarchyFlagsUpdater();
            inst fn SetTopElementUnderPointer_EventBase0(pointerId: i32, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "SetTopElementUnderPointer";
            inst fn SetTopElementUnderPointer_Vector2_1(pointerId: i32, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, position: crate::UnityEngine::Vector2) = "SetTopElementUnderPointer";
            abstract(37) fn SetUpdater(updater: __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>, phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase);
            abstract(27) fn TickSchedulingUpdaters();
            inst fn TimeSinceStartupMs() -> i64;
            inst fn TimeSinceStartupSeconds() -> f64;
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionAdded(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionAdded";
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionRemoved(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionRemoved";
            abstract(29) fn UpdateAnimations();
            abstract(30) fn UpdateBindings();
            abstract(31) fn UpdateDataBinding();
            inst fn UpdateElementUnderPointers() -> bool;
            abstract(28) fn UpdateForRepaint();
            abstract(26) fn ValidateLayout();
            inst fn _ctor() = ".ctor";
            inst fn add_atlasChanged(value: __il::Gc<crate::System::Action>);
            inst fn add_hierarchyChanged(value: __il::Gc<crate::UnityEngine::UIElements::HierarchyEvent>);
            inst fn add_isFlatChanged(value: __il::Gc<crate::System::Action>);
            inst fn add_panelDisposed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>);
            abstract(19) fn get_IMGUIContainersCount() -> i32;
            abstract(13) fn get_IMGUIEventInterests() -> crate::UnityEngine::EventInterests;
            inst fn get_TimeSinceStartupFunc() -> __il::Gc<crate::UnityEngine::UIElements::TimeFunction>;
            abstract(55) fn get_atlas() -> __il::Gc<crate::UnityEngine::UIElements::AtlasBase>;
            inst fn get_clearSettings() -> crate::UnityEngine::UIElements::PanelClearSettings;
            abstract(50) fn get_contextType() -> crate::UnityEngine::UIElements::ContextType;
            inst fn get_contextualMenuManager() -> __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>;
            virtual(40) fn get_cursorManager() -> __il::Gc<crate::UnityEngine::UIElements::ICursorManager>;
            virtual(43) fn get_dataBindingManager() -> __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>;
            abstract(46) fn get_dispatcher() -> __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>;
            inst fn get_disposed() -> bool;
            inst fn get_duringLayoutPhase() -> bool;
            abstract(21) fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            abstract(18) fn get_getViewDataDictionary() -> __il::Gc<crate::UnityEngine::UIElements::GetViewDataDictionary>;
            abstract(35) fn get_hierarchyVersion() -> u32;
            inst fn get_isDirty() -> bool;
            inst fn get_isFlat() -> bool;
            abstract(15) fn get_ownerObject() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            inst fn get_referenceSpritePixelsPerUnit() -> f32;
            virtual(38) fn get_repaintData() -> __il::Gc<crate::UnityEngine::UIElements::RepaintData>;
            abstract(34) fn get_repaintVersion() -> u32;
            abstract(23) fn get_rootIMGUIContainer() -> __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>;
            abstract(17) fn get_saveViewData() -> __il::Gc<crate::UnityEngine::UIElements::SavePersistentViewData>;
            inst fn get_scale() -> f32;
            inst fn get_scaledPixelsPerPoint() -> f32;
            inst fn get_scheduler() -> __il::Gc<crate::UnityEngine::UIElements::TimerEventScheduler>;
            abstract(48) fn get_styleAnimationSystem() -> __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>;
            inst fn get_uiElementsBridge() -> __il::Gc<crate::UnityEngine::UIElements::UIElementsBridge>;
            abstract(33) fn get_version() -> u32;
            abstract(45) fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_atlasChanged(value: __il::Gc<crate::System::Action>);
            inst fn remove_hierarchyChanged(value: __il::Gc<crate::UnityEngine::UIElements::HierarchyEvent>);
            inst fn remove_isFlatChanged(value: __il::Gc<crate::System::Action>);
            inst fn remove_panelDisposed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>);
            abstract(20) fn set_IMGUIContainersCount(value: i32);
            abstract(14) fn set_IMGUIEventInterests(value: crate::UnityEngine::EventInterests);
            abstract(56) fn set_atlas(value: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn set_clearSettings(value: crate::UnityEngine::UIElements::PanelClearSettings);
            inst fn set_contextualMenuManager(value: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>);
            virtual(41) fn set_cursorManager(value: __il::Gc<crate::UnityEngine::UIElements::ICursorManager>);
            virtual(44) fn set_dataBindingManager(value: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>);
            abstract(47) fn set_dispatcher(value: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            inst fn set_disposed(value: bool);
            inst fn set_duringLayoutPhase(value: bool);
            abstract(22) fn set_focusController(value: __il::Gc<crate::UnityEngine::UIElements::FocusController>);
            inst fn set_isFlat(value: bool);
            abstract(16) fn set_ownerObject(value: __il::Gc<crate::UnityEngine::ScriptableObject>);
            inst fn set_referenceSpritePixelsPerUnit(value: f32);
            virtual(39) fn set_repaintData(value: __il::Gc<crate::UnityEngine::UIElements::RepaintData>);
            inst fn set_scale(value: f32);
            abstract(49) fn set_styleAnimationSystem(value: __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>);
        }
    }
}
