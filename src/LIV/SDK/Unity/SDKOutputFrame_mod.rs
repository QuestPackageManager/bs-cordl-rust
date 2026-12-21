use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKOutputFrame")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKOutputFrame", feature = "LIV+SDK+Unity+SDKOutputFrame")]
    struct SDKOutputFrame {
        fields {
            pub renderingPipeline: crate::LIV::SDK::Unity::RENDERING_PIPELINE,
            pub trackedSpace: crate::LIV::SDK::Unity::SDKTrackedSpace,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKOutputFrame;
        }
    }
}
