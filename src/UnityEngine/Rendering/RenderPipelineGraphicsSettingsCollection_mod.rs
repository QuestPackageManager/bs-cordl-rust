use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGraphicsSettingsCollection")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineGraphicsSettingsCollection", feature = "UnityEngine+Rendering+RenderPipelineGraphicsSettingsCollection")]
    class RenderPipelineGraphicsSettingsCollection: __il::Il2CppObject {
        fields {
            pub m_List: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_settingsList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>>>;
        }
    }
}
