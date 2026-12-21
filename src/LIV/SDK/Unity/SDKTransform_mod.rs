use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKTransform")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKTransform", feature = "LIV+SDK+Unity+SDKTransform")]
    struct SDKTransform {
        fields {
            pub localPosition: crate::LIV::SDK::Unity::SDKVector3,
            pub localRotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub localScale: crate::LIV::SDK::Unity::SDKVector3,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKTransform;
        }
    }
}
