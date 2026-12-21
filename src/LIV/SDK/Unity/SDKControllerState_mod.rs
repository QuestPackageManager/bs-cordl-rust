use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKControllerState")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKControllerState", feature = "LIV+SDK+Unity+SDKControllerState")]
    struct SDKControllerState {
        fields {
            pub hmdposition: crate::LIV::SDK::Unity::SDKVector3,
            pub hmdrotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub calibrationcameraposition: crate::LIV::SDK::Unity::SDKVector3,
            pub calibrationcamerarotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub cameraposition: crate::LIV::SDK::Unity::SDKVector3,
            pub camerarotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub leftposition: crate::LIV::SDK::Unity::SDKVector3,
            pub leftrotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub rightposition: crate::LIV::SDK::Unity::SDKVector3,
            pub rightrotation: crate::LIV::SDK::Unity::SDKQuaternion,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKControllerState;
        }
    }
}
