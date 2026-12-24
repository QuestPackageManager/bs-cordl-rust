use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderPipelineResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderPipelineResources", feature = "UnityEngine+Rendering+RenderPipelineResources")]
    class RenderPipelineResources: crate::UnityEngine::ScriptableObject, contract = RenderPipelineResources_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_packagePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_packagePath_Internal() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
