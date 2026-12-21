use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RenderingParamsSetupApplicator")]
cordl_type! {
    #[il2cpp("", "RenderingParamsSetupApplicator", feature = "RenderingParamsSetupApplicator")]
    class RenderingParamsSetupApplicator: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRenderingParamsApplicator,
        }
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
        }
        methods {
            inst fn Apply(sceneType: crate::GlobalNamespace::SceneType, optionalEnvironmentSerializedName: __il::Gc<__il::Il2CppString>);
            inst fn ApplyGraphicsSettings(sceneType: crate::GlobalNamespace::SceneType, optionalEnvironmentSerializedName: __il::Gc<__il::Il2CppString>);
            inst fn ApplyMainSettings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
