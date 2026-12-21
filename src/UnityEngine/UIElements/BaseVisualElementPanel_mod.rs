use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVisualElementPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVisualElementPanel", feature = "UnityEngine+UIElements+BaseVisualElementPanel")]
    class BaseVisualElementPanel: __il::Il2CppObject {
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
            pub _disposed_k__BackingField: bool,
            pub m_TopElementUnderPointers: __il::Gc<crate::UnityEngine::UIElements::ElementUnderPointer>,
            pub isFlatChanged: __il::Gc<crate::System::Action>,
            pub m_IsFlat: bool,
            pub atlasChanged: __il::Gc<crate::System::Action>,
            pub hierarchyChanged: __il::Gc<crate::UnityEngine::UIElements::HierarchyEvent>,
            pub beforeUpdate: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::IPanel>>>,
        }
        methods {
            virtual(28) fn ApplyStyles();
            inst fn ClearCachedElementUnderPointer(pointerId: i32, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn CommitElementUnderPointers();
            inst fn Dispose_0() = "Dispose";
            virtual(22) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn GetTopElementUnderPointer(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(50) fn GetUpdater(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>;
            inst fn InvokeAtlasChanged();
            inst fn InvokeBeforeUpdate();
            inst fn InvokeHierarchyChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeType: crate::UnityEngine::UIElements::HierarchyChangeType, additionalContext: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            ctor fn New();
            virtual(32) fn OnVersionChanged(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeTypeFlag: crate::UnityEngine::UIElements::VersionChangeType);
            virtual(48) fn Pick(point: crate::UnityEngine::Vector2) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(49) fn PickAll(point: crate::UnityEngine::Vector2, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn RecomputeTopElementUnderPointer(pointerId: i32, pointerPos: crate::UnityEngine::Vector2, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(53) fn Render();
            virtual(23) fn Repaint(e: __il::Gc<crate::UnityEngine::Event>);
            inst fn SendEvent(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn SetSpecializedHierarchyFlagsUpdater();
            virtual(33) fn SetUpdater(updater: __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>, phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase);
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionAdded(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionAdded";
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionRemoved(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionRemoved";
            virtual(26) fn UpdateAnimations();
            virtual(27) fn UpdateBindings();
            inst fn UpdateElementUnderPointers();
            virtual(24) fn ValidateFocus();
            virtual(25) fn ValidateLayout();
            inst fn _ctor() = ".ctor";
            inst fn add_atlasChanged(value: __il::Gc<crate::System::Action>);
            inst fn add_hierarchyChanged(value: __il::Gc<crate::UnityEngine::UIElements::HierarchyEvent>);
            inst fn add_isFlatChanged(value: __il::Gc<crate::System::Action>);
            inst fn add_panelDisposed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>);
            virtual(17) fn get_IMGUIContainersCount() -> i32;
            virtual(11) fn get_IMGUIEventInterests() -> crate::UnityEngine::EventInterests;
            virtual(51) fn get_atlas() -> __il::Gc<crate::UnityEngine::UIElements::AtlasBase>;
            inst fn get_clearSettings() -> crate::UnityEngine::UIElements::PanelClearSettings;
            virtual(47) fn get_contextType() -> crate::UnityEngine::UIElements::ContextType;
            inst fn get_contextualMenuManager() -> __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>;
            virtual(36) fn get_cursorManager() -> __il::Gc<crate::UnityEngine::UIElements::ICursorManager>;
            virtual(39) fn get_dataBindingManager() -> __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>;
            virtual(42) fn get_dispatcher() -> __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>;
            inst fn get_disposed() -> bool;
            inst fn get_duringLayoutPhase() -> bool;
            virtual(19) fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            virtual(16) fn get_getViewDataDictionary() -> __il::Gc<crate::UnityEngine::UIElements::GetViewDataDictionary>;
            virtual(31) fn get_hierarchyVersion() -> u32;
            inst fn get_isFlat() -> bool;
            virtual(13) fn get_ownerObject() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            inst fn get_referenceSpritePixelsPerUnit() -> f32;
            virtual(34) fn get_repaintData() -> __il::Gc<crate::UnityEngine::UIElements::RepaintData>;
            virtual(21) fn get_rootIMGUIContainer() -> __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>;
            virtual(15) fn get_saveViewData() -> __il::Gc<crate::UnityEngine::UIElements::SavePersistentViewData>;
            inst fn get_scale() -> f32;
            inst fn get_scaledPixelsPerPoint() -> f32;
            virtual(44) fn get_scheduler() -> __il::Gc<crate::UnityEngine::UIElements::IScheduler>;
            virtual(45) fn get_styleAnimationSystem() -> __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>;
            inst fn get_uiElementsBridge() -> __il::Gc<crate::UnityEngine::UIElements::UIElementsBridge>;
            virtual(30) fn get_version() -> u32;
            virtual(41) fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_atlasChanged(value: __il::Gc<crate::System::Action>);
            inst fn remove_hierarchyChanged(value: __il::Gc<crate::UnityEngine::UIElements::HierarchyEvent>);
            inst fn remove_isFlatChanged(value: __il::Gc<crate::System::Action>);
            inst fn remove_panelDisposed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>);
            virtual(18) fn set_IMGUIContainersCount(value: i32);
            virtual(12) fn set_IMGUIEventInterests(value: crate::UnityEngine::EventInterests);
            virtual(52) fn set_atlas(value: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn set_clearSettings(value: crate::UnityEngine::UIElements::PanelClearSettings);
            inst fn set_contextualMenuManager(value: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>);
            virtual(37) fn set_cursorManager(value: __il::Gc<crate::UnityEngine::UIElements::ICursorManager>);
            virtual(40) fn set_dataBindingManager(value: __il::Gc<crate::UnityEngine::UIElements::DataBindingManager>);
            virtual(43) fn set_dispatcher(value: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>);
            inst fn set_disposed(value: bool);
            inst fn set_duringLayoutPhase(value: bool);
            virtual(20) fn set_focusController(value: __il::Gc<crate::UnityEngine::UIElements::FocusController>);
            inst fn set_isFlat(value: bool);
            virtual(14) fn set_ownerObject(value: __il::Gc<crate::UnityEngine::ScriptableObject>);
            inst fn set_referenceSpritePixelsPerUnit(value: f32);
            virtual(35) fn set_repaintData(value: __il::Gc<crate::UnityEngine::UIElements::RepaintData>);
            inst fn set_scale(value: f32);
            virtual(46) fn set_styleAnimationSystem(value: __il::Gc<crate::UnityEngine::UIElements::IStylePropertyAnimationSystem>);
        }
    }
}
