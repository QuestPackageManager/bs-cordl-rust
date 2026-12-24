use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OculusQuestSupport+OculusQuestFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.OculusQuestSupport", "OculusQuestFeature", feature = "UnityEngine+XR+OpenXR+Features+OculusQuestSupport+OculusQuestFeature")]
    class OculusQuestFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x69, marker = UnityObject {
        fields {
            pub targetQuest: bool,
            pub targetQuest2: bool,
        }
        consts {
            featureId: &'static str = "com.unity.openxr.feature.oculusquest";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
