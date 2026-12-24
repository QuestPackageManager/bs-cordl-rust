use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IVolumeDebugSettings2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IVolumeDebugSettings2", feature = "UnityEngine+Rendering+IVolumeDebugSettings2")]
    interface IVolumeDebugSettings2, contract = IVolumeDebugSettings2_Methods {
        implements {
            crate::UnityEngine::Rendering::IVolumeDebugSettings,
        }
        methods {
            virtual(0) fn get_targetRenderPipeline() -> __il::Gc<crate::System::Type>;
            virtual(1) fn get_volumeComponentsPathAndType() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Type>>>>;
        }
    }
}
