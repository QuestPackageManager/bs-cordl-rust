use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGlobalSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineGlobalSettings", feature = "UnityEngine+Rendering+RenderPipelineGlobalSettings")]
    class RenderPipelineGlobalSettings: crate::UnityEngine::ScriptableObject, contract = RenderPipelineGlobalSettings_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub _settingsMap_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, i32>>,
        }
        methods {
            inst fn Contains(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            inst fn GetSettingsImplementingInterface<TSettingsInterfaceType>(settings: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<TSettingsInterfaceType>>>) -> bool;
            ctor fn New();
            virtual(8) fn OnAfterDeserialize();
            virtual(7) fn OnBeforeSerialize();
            inst fn RecreateSettingsMap();
            inst fn TryGet(_cordl_type: __il::Gc<crate::System::Type>, settings: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>>) -> bool;
            inst fn TryGetFirstSettingsImplementingInterface<TSettingsInterfaceType>(settings: __il::ByRefMut<TSettingsInterfaceType>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_settingsList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>>>;
            inst fn get_settingsMap() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, i32>>;
        }
    }
}
