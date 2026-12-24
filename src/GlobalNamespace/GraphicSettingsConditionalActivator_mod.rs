use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GraphicSettingsConditionalActivator")]
cordl_type! {
    #[il2cpp("", "GraphicSettingsConditionalActivator", feature = "GraphicSettingsConditionalActivator")]
    class GraphicSettingsConditionalActivator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _activatorType: crate::GlobalNamespace::GraphicSettingsConditionalActivator_ActivatorType,
            pub _activateOnFalse: bool,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
        }
        types {
            #[cfg(feature = "GraphicSettingsConditionalActivator+ActivatorType")]
            pub ActivatorType = crate::GlobalNamespace::GraphicSettingsConditionalActivator_ActivatorType;
        }
        methods {
            inst fn GetGraphicsActivatorType() -> bool;
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GraphicSettingsConditionalActivator+ActivatorType")]
cordl_type! {
    #[il2cpp("", "GraphicSettingsConditionalActivator/ActivatorType")]
    enum GraphicSettingsConditionalActivator_ActivatorType: i32 {
        burnmarkTrails = 2i32,
        depthTexture = 1i32,
        screenDisplacement = 3i32,
        smoke = 0i32,
    }
}
