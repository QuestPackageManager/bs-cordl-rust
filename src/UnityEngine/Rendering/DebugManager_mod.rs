use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugManager", feature = "UnityEngine+Rendering+DebugManager")]
    class DebugManager: __il::Il2CppObject {
        fields {
            pub m_DebugActions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugActionDesc>>>,
            pub m_DebugActionStates: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugActionState>>>,
            pub debugActionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>,
            pub editorUIState: __il::Gc<crate::UnityEngine::Rendering::DebugManager_UIState>,
            pub m_EnableRuntimeUI: bool,
            pub runtimeUIState: __il::Gc<crate::UnityEngine::Rendering::DebugManager_UIState>,
            pub m_ReadOnlyPanels: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>>,
            pub m_Panels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>>,
            pub onDisplayRuntimeUIChanged: __il::Gc<crate::System::Action_1<bool>>,
            pub onSetDirty: __il::Gc<crate::System::Action>,
            pub resetData: __il::Gc<crate::System::Action>,
            pub refreshEditorRequested: bool,
            pub m_RequestedPanelIndex: crate::System::Nullable_1<i32>,
            pub m_Root: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_RootUICanvas: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerCanvas>,
            pub m_PersistentRoot: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_RootUIPersistentCanvas: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerPersistentCanvas>,
        }
        consts {
            kDPadHorizontal: &'static str = "Debug Horizontal";
            kDPadVertical: &'static str = "Debug Vertical";
            kDebugNextBtn: &'static str = "Debug Next";
            kDebugPreviousBtn: &'static str = "Debug Previous";
            kEnableDebug: &'static str = "Enable Debug";
            kEnableDebugBtn1: &'static str = "Enable Debug Button 1";
            kEnableDebugBtn2: &'static str = "Enable Debug Button 2";
            kMultiplierBtn: &'static str = "Debug Multiplier";
            kPersistentBtn: &'static str = "Debug Persistent";
            kResetBtn: &'static str = "Debug Reset";
            kValidateBtn: &'static str = "Debug Validate";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugManager+UIMode")]
            pub UIMode = crate::UnityEngine::Rendering::DebugManager_UIMode;
            #[cfg(feature = "UnityEngine+Rendering+DebugManager+UIState")]
            pub UIState = crate::UnityEngine::Rendering::DebugManager_UIState;
        }
        methods {
            inst fn AddAction(action: crate::UnityEngine::Rendering::DebugAction, desc: __il::Gc<crate::UnityEngine::Rendering::DebugActionDesc>);
            inst fn ChangeSelection(widget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>, fromNext: bool);
            inst fn EnableInputActions();
            inst fn EnsurePersistentCanvas();
            inst fn FindPanelIndex(displayName: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetAction(action: crate::UnityEngine::Rendering::DebugAction) -> f32;
            inst fn GetActionReleaseScrollTarget() -> bool;
            inst fn GetActionToggleDebugMenuWithTouch() -> bool;
            inst fn GetItem_DebugUI_IContainer1(queryPath: __il::Gc<__il::Il2CppString>, container: __il::Gc<crate::UnityEngine::Rendering::DebugUI_IContainer>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget> = "GetItem";
            inst fn GetItem_Il2CppString0(queryPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget> = "GetItem";
            inst fn GetItems(flags: crate::UnityEngine::Rendering::DebugUI_Flags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn GetItemsFromContainer(flags: crate::UnityEngine::Rendering::DebugUI_Flags, container: __il::Gc<crate::UnityEngine::Rendering::DebugUI_IContainer>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn GetPanel(displayName: __il::Gc<__il::Il2CppString>, createIfNull: bool, groupIndex: i32, overrideIfExist: bool) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>;
            inst fn GetRequestedEditorWindowPanelIndex() -> crate::System::Nullable_1<i32>;
            inst fn GetState() -> i32;
            ctor fn New();
            inst fn OnPanelDirty(panel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>);
            inst fn PanelDiplayName(panelIndex: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn PanelDisplayName(panelIndex: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn PanelIndex(displayName: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn ReDrawOnScreenDebug();
            inst fn RefreshEditor();
            inst fn RegisterActions();
            inst fn RegisterData(data: __il::Gc<crate::UnityEngine::Rendering::IDebugData>);
            inst fn RegisterInputs();
            inst fn RegisterRootCanvas(root: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerCanvas>);
            inst fn RemovePanel_DebugUI_Panel1(panel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>) = "RemovePanel";
            inst fn RemovePanel_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>) = "RemovePanel";
            inst fn RequestEditorWindowPanelIndex(index: i32);
            inst fn Reset();
            inst fn SampleAction(actionIndex: i32);
            inst fn SetScrollTarget(widget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
            inst fn ToggleEditorUI(open: bool);
            inst fn TogglePersistent(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>, forceTupleIndex: crate::System::Nullable_1<i32>);
            inst fn UnregisterData(data: __il::Gc<crate::UnityEngine::Rendering::IDebugData>);
            inst fn UpdateAction(actionIndex: i32);
            inst fn UpdateActions();
            inst fn UpdateReadOnlyCollection();
            inst fn _ctor() = ".ctor";
            inst fn add_onDisplayRuntimeUIChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn add_onSetDirty(value: __il::Gc<crate::System::Action>);
            inst fn add_resetData(value: __il::Gc<crate::System::Action>);
            static fn add_windowStateChanged(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::DebugManager_UIMode, bool>>);
            inst fn get_displayEditorUI() -> bool;
            inst fn get_displayPersistentRuntimeUI() -> bool;
            inst fn get_displayRuntimeUI() -> bool;
            inst fn get_enableRuntimeUI() -> bool;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::DebugManager>;
            inst fn get_isAnyDebugUIActive() -> bool;
            inst fn get_panels() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>>>;
            inst fn remove_onDisplayRuntimeUIChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn remove_onSetDirty(value: __il::Gc<crate::System::Action>);
            inst fn remove_resetData(value: __il::Gc<crate::System::Action>);
            static fn remove_windowStateChanged(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::DebugManager_UIMode, bool>>);
            inst fn set_displayEditorUI(value: bool);
            inst fn set_displayPersistentRuntimeUI(value: bool);
            inst fn set_displayRuntimeUI(value: bool);
            inst fn set_enableRuntimeUI(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugManager+UIMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugManager/UIMode")]
    enum DebugManager_UIMode: i32 {
        EditorMode = 0i32,
        RuntimeMode = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugManager+UIState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugManager/UIState", feature = "UnityEngine+Rendering+DebugManager+UIState")]
    class DebugManager_UIState: __il::Il2CppObject {
        fields {
            pub mode: crate::UnityEngine::Rendering::DebugManager_UIMode,
            pub m_Open: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_open() -> bool;
            inst fn set_open(value: bool);
        }
    }
}
