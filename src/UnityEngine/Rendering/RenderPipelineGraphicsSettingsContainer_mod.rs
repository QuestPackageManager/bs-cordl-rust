use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGraphicsSettingsContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineGraphicsSettingsContainer", feature = "UnityEngine+Rendering+RenderPipelineGraphicsSettingsContainer")]
    class RenderPipelineGraphicsSettingsContainer: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_RuntimeSettings: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineGraphicsSettingsCollection>,
        }
        methods {
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn _ctor() = ".ctor";
            inst fn get_settingsList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>>>;
        }
    }
}
