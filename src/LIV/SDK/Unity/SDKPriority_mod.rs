use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKPriority")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKPriority", feature = "LIV+SDK+Unity+SDKPriority")]
    struct SDKPriority {
        fields {
            pub pose: i8,
            pub clipPlane: i8,
            pub stage: i8,
            pub resolution: i8,
            pub feature: i8,
            pub nearFarAdjustment: i8,
            pub groundPlane: i8,
            pub reserved2: i8,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKPriority;
        }
    }
}
