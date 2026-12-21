use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKClipPlane")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKClipPlane", feature = "LIV+SDK+Unity+SDKClipPlane")]
    struct SDKClipPlane {
        fields {
            pub transform: crate::LIV::SDK::Unity::SDKMatrix4x4,
            pub width: i32,
            pub height: i32,
            pub tesselation: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKClipPlane;
        }
    }
}
