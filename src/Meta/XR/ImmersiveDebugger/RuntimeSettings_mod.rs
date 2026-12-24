use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+RuntimeSettings")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "RuntimeSettings", feature = "Meta+XR+ImmersiveDebugger+RuntimeSettings")]
    class RuntimeSettings: crate::GlobalNamespace::OVRRuntimeAssetsBase, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub debugTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugData>>>,
            pub debugTypesDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>,
            pub immersiveDebuggerEnabled: bool,
            pub immersiveDebuggerDisplayAtStartup: bool,
            pub showInspectors: bool,
            pub showConsole: bool,
            pub followOverride: bool,
            pub rotateOverride: bool,
            pub showInfoLog: bool,
            pub showWarningLog: bool,
            pub showErrorLog: bool,
            pub collapsedIdenticalLogEntries: bool,
            pub maximumNumberOfLogEntries: i32,
            pub panelDistance: crate::Meta::XR::ImmersiveDebugger::RuntimeSettings_DistanceOption,
            pub createEventSystem: bool,
            pub automaticLayerCullingUpdate: bool,
            pub panelLayer: i32,
            pub meshRendererLayer: i32,
            pub overlayDepth: i32,
            pub inspectedDataEnabled: __il::Gc<crate::System::Collections::Generic::List_1<bool>>,
            pub inspectedDataAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedData>>>,
            pub useCustomIntegrationConfig: bool,
            pub customIntegrationConfigClassName: __il::Gc<__il::Il2CppString>,
            pub hierarchyViewShowsPrivateMembers: bool,
            pub clickButton: crate::GlobalNamespace::OVRInput_Button,
            pub toggleFollowTranslationButton: crate::GlobalNamespace::OVRInput_Button,
            pub toggleFollowRotationButton: crate::GlobalNamespace::OVRInput_Button,
            pub immersiveDebuggerToggleDisplayButton: crate::GlobalNamespace::OVRInput_Button,
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+RuntimeSettings+DistanceOption")]
            pub DistanceOption = crate::Meta::XR::ImmersiveDebugger::RuntimeSettings_DistanceOption;
        }
        methods {
            static fn Init();
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn _ctor() = ".ctor";
            static fn add_OnImmersiveDebuggerEnabledChanged(value: __il::Gc<crate::System::Action>);
            inst fn get_AutomaticLayerCullingUpdate() -> bool;
            inst fn get_ClickButton() -> crate::GlobalNamespace::OVRInput_Button;
            inst fn get_CollapsedIdenticalLogEntries() -> bool;
            inst fn get_CreateEventSystem() -> bool;
            inst fn get_CustomIntegrationConfigClassName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FollowOverride() -> bool;
            inst fn get_HierarchyViewShowsPrivateMembers() -> bool;
            inst fn get_ImmersiveDebuggerDisplayAtStartup() -> bool;
            inst fn get_ImmersiveDebuggerEnabled() -> bool;
            inst fn get_ImmersiveDebuggerToggleDisplayButton() -> crate::GlobalNamespace::OVRInput_Button;
            inst fn get_InspectedDataAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedData>>>;
            inst fn get_InspectedDataEnabled() -> __il::Gc<crate::System::Collections::Generic::List_1<bool>>;
            static fn get_Instance() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::RuntimeSettings>;
            inst fn get_MaximumNumberOfLogEntries() -> i32;
            inst fn get_MeshRendererLayer() -> i32;
            inst fn get_OverlayDepth() -> i32;
            inst fn get_PanelDistance() -> crate::Meta::XR::ImmersiveDebugger::RuntimeSettings_DistanceOption;
            inst fn get_PanelLayer() -> i32;
            inst fn get_RotateOverride() -> bool;
            inst fn get_ShowConsole() -> bool;
            inst fn get_ShowErrorLog() -> bool;
            inst fn get_ShowInfoLog() -> bool;
            inst fn get_ShowInspectors() -> bool;
            inst fn get_ShowWarningLog() -> bool;
            inst fn get_ToggleFollowRotationButton() -> crate::GlobalNamespace::OVRInput_Button;
            inst fn get_ToggleFollowTranslationButton() -> crate::GlobalNamespace::OVRInput_Button;
            inst fn get_UseCustomIntegrationConfig() -> bool;
            static fn remove_OnImmersiveDebuggerEnabledChanged(value: __il::Gc<crate::System::Action>);
            inst fn set_AutomaticLayerCullingUpdate(value: bool);
            inst fn set_ClickButton(value: crate::GlobalNamespace::OVRInput_Button);
            inst fn set_CollapsedIdenticalLogEntries(value: bool);
            inst fn set_CreateEventSystem(value: bool);
            inst fn set_CustomIntegrationConfigClassName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_FollowOverride(value: bool);
            inst fn set_HierarchyViewShowsPrivateMembers(value: bool);
            inst fn set_ImmersiveDebuggerDisplayAtStartup(value: bool);
            inst fn set_ImmersiveDebuggerEnabled(value: bool);
            inst fn set_ImmersiveDebuggerToggleDisplayButton(value: crate::GlobalNamespace::OVRInput_Button);
            inst fn set_InspectedDataAssets(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedData>>>);
            inst fn set_InspectedDataEnabled(value: __il::Gc<crate::System::Collections::Generic::List_1<bool>>);
            inst fn set_MaximumNumberOfLogEntries(value: i32);
            inst fn set_MeshRendererLayer(value: i32);
            inst fn set_OverlayDepth(value: i32);
            inst fn set_PanelDistance(value: crate::Meta::XR::ImmersiveDebugger::RuntimeSettings_DistanceOption);
            inst fn set_PanelLayer(value: i32);
            inst fn set_RotateOverride(value: bool);
            inst fn set_ShowConsole(value: bool);
            inst fn set_ShowErrorLog(value: bool);
            inst fn set_ShowInfoLog(value: bool);
            inst fn set_ShowInspectors(value: bool);
            inst fn set_ShowWarningLog(value: bool);
            inst fn set_ToggleFollowRotationButton(value: crate::GlobalNamespace::OVRInput_Button);
            inst fn set_ToggleFollowTranslationButton(value: crate::GlobalNamespace::OVRInput_Button);
            inst fn set_UseCustomIntegrationConfig(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+RuntimeSettings+DistanceOption")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "RuntimeSettings/DistanceOption")]
    enum RuntimeSettings_DistanceOption: i32 {
        Close = 0i32,
        Default = 1i32,
        Far = 2i32,
    }
}
