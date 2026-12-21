use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeGlobalSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeGlobalSettings", feature = "UnityEngine+Rendering+ProbeVolumeGlobalSettings")]
    class ProbeVolumeGlobalSettings: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: i32,
            pub m_ProbeVolumeDisableStreamingAssets: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_probeVolumeDisableStreamingAssets() -> bool;
            inst fn get_version() -> i32;
            inst fn set_probeVolumeDisableStreamingAssets(value: bool);
        }
    }
}
