use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineGraphicsSettingsExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineGraphicsSettingsExtensions", feature = "UnityEngine+Rendering+RenderPipelineGraphicsSettingsExtensions")]
    class RenderPipelineGraphicsSettingsExtensions: __il::Il2CppObject {
        methods {
            static fn SetValueAndNotify<T>(settings: __il::Gc<crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings>, currentPropertyValue: __il::ByRefMut<T>, newValue: T, propertyName: __il::Gc<__il::Il2CppString>);
        }
    }
}
