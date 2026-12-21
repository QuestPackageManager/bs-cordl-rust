use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeSceneData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeSceneData", feature = "UnityEngine+Rendering+ProbeVolumeSceneData")]
    class ProbeVolumeSceneData: __il::Il2CppObject {
        fields {
            pub parentAsset: __il::Gc<crate::UnityEngine::Object>,
            pub obsoleteSceneBounds: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::Bounds>>,
            pub obsoleteHasProbeVolumes: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<__il::Gc<__il::Il2CppString>, bool>>,
        }
        methods {
            ctor fn New(parentAsset: __il::Gc<crate::UnityEngine::Object>);
            inst fn SetParentObject(parent: __il::Gc<crate::UnityEngine::Object>);
            inst fn _ctor(parentAsset: __il::Gc<crate::UnityEngine::Object>) = ".ctor";
        }
    }
}
