use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+MetaQuestSupport+MetaQuestFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.MetaQuestSupport", "MetaQuestFeature", feature = "UnityEngine+XR+OpenXR+Features+MetaQuestSupport+MetaQuestFeature")]
    class MetaQuestFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        consts {
            ambientOcclusionScriptName: &'static str = "ScreenSpaceAmbientOcclusion";
            featureId: &'static str = "com.unity.openxr.feature.metaquest";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+MetaQuestSupport+MetaQuestFeature+TargetDevice")]
            pub TargetDevice = crate::UnityEngine::XR::OpenXR::Features::MetaQuestSupport::MetaQuestFeature_TargetDevice;
        }
        methods {
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+MetaQuestSupport+MetaQuestFeature+TargetDevice"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.MetaQuestSupport", "MetaQuestFeature/TargetDevice", feature = "UnityEngine+XR+OpenXR+Features+MetaQuestSupport+MetaQuestFeature+TargetDevice")]
    struct MetaQuestFeature_TargetDevice {
        fields {
            pub visibleName: __il::Gc<__il::Il2CppString>,
            pub manifestName: __il::Gc<__il::Il2CppString>,
            pub enabled: bool,
            pub active: bool,
        }
    }
}
