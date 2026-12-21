use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKResolution")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKResolution", feature = "LIV+SDK+Unity+SDKResolution")]
    struct SDKResolution {
        fields {
            pub width: i32,
            pub height: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_zero() -> crate::LIV::SDK::Unity::SDKResolution;
        }
    }
}
