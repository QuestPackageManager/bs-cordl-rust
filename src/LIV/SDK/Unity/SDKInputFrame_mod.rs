use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKInputFrame")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKInputFrame", feature = "LIV+SDK+Unity+SDKInputFrame")]
    struct SDKInputFrame {
        fields {
            pub pose: crate::LIV::SDK::Unity::SDKPose,
            pub clipPlane: crate::LIV::SDK::Unity::SDKClipPlane,
            pub stageTransform: crate::LIV::SDK::Unity::SDKTransform,
            pub features: crate::LIV::SDK::Unity::FEATURES,
            pub groundClipPlane: crate::LIV::SDK::Unity::SDKClipPlane,
            pub frameid: u64,
            pub referenceframe: u64,
            pub priority: crate::LIV::SDK::Unity::SDKPriority,
        }
        methods {
            inst fn ObtainControl();
            inst fn ReleaseControl();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKInputFrame;
        }
    }
}
