use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeComponentMenuForRenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeComponentMenuForRenderPipeline", feature = "UnityEngine+Rendering+VolumeComponentMenuForRenderPipeline")]
    class VolumeComponentMenuForRenderPipeline: crate::UnityEngine::Rendering::VolumeComponentMenu {
        fields {
            pub _pipelineTypes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New(menu: __il::Gc<__il::Il2CppString>, pipelineTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(menu: __il::Gc<__il::Il2CppString>, pipelineTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn get_pipelineTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
        }
    }
}
