use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelInputConfiguration")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelInputConfiguration", feature = "UnityEngine+UIElements+PanelInputConfiguration")]
    class PanelInputConfiguration: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Settings: crate::UnityEngine::UIElements::PanelInputConfiguration_Settings,
        }
        consts {
            SettingsProperty: &'static str = "m_Settings";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+PanelInputConfiguration+PanelInputRedirection")]
            pub PanelInputRedirection = crate::UnityEngine::UIElements::PanelInputConfiguration_PanelInputRedirection;
            #[cfg(feature = "UnityEngine+UIElements+PanelInputConfiguration+Settings")]
            pub Settings = crate::UnityEngine::UIElements::PanelInputConfiguration_Settings;
        }
        methods {
            static fn Apply(input: __il::Gc<crate::UnityEngine::UIElements::PanelInputConfiguration>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_autoCreatePanelComponents() -> bool;
            static fn get_current() -> __il::Gc<crate::UnityEngine::UIElements::PanelInputConfiguration>;
            inst fn get_defaultEventCameraIsMainCamera() -> bool;
            inst fn get_eventCameras() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>;
            inst fn get_interactionLayers() -> crate::UnityEngine::LayerMask;
            inst fn get_maxInteractionDistance() -> f32;
            inst fn get_panelInputRedirection() -> crate::UnityEngine::UIElements::PanelInputConfiguration_PanelInputRedirection;
            inst fn get_processWorldSpaceInput() -> bool;
            inst fn get_settings() -> crate::UnityEngine::UIElements::PanelInputConfiguration_Settings;
            inst fn set_autoCreatePanelComponents(value: bool);
            static fn set_current(value: __il::Gc<crate::UnityEngine::UIElements::PanelInputConfiguration>);
            inst fn set_defaultEventCameraIsMainCamera(value: bool);
            inst fn set_eventCameras(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>);
            inst fn set_interactionLayers(value: crate::UnityEngine::LayerMask);
            inst fn set_maxInteractionDistance(value: f32);
            inst fn set_panelInputRedirection(value: crate::UnityEngine::UIElements::PanelInputConfiguration_PanelInputRedirection);
            inst fn set_processWorldSpaceInput(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelInputConfiguration+PanelInputRedirection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelInputConfiguration/PanelInputRedirection")]
    enum PanelInputConfiguration_PanelInputRedirection: i32 {
        Always = 2i32,
        AutoSwitch = 0i32,
        Never = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelInputConfiguration+Settings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelInputConfiguration/Settings", feature = "UnityEngine+UIElements+PanelInputConfiguration+Settings")]
    struct PanelInputConfiguration_Settings {
        fields {
            pub m_ProcessWorldSpaceInput: bool,
            pub m_InteractionLayers: crate::UnityEngine::LayerMask,
            pub m_MaxInteractionDistance: f32,
            pub m_DefaultEventCameraIsMainCamera: bool,
            pub m_EventCameras: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_PanelInputRedirection: crate::UnityEngine::UIElements::PanelInputConfiguration_PanelInputRedirection,
            pub m_AutoCreatePanelComponents: bool,
        }
        methods {
            static fn get_Default() -> crate::UnityEngine::UIElements::PanelInputConfiguration_Settings;
            inst fn get_autoCreatePanelComponents() -> bool;
            inst fn get_defaultEventCameraIsMainCamera() -> bool;
            inst fn get_eventCameras() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Camera>>>;
            inst fn get_interactionLayers() -> crate::UnityEngine::LayerMask;
            inst fn get_maxInteractionDistance() -> f32;
            inst fn get_panelInputRedirection() -> crate::UnityEngine::UIElements::PanelInputConfiguration_PanelInputRedirection;
            inst fn get_processWorldSpaceInput() -> bool;
        }
    }
}
