use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKPose")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKPose", feature = "LIV+SDK+Unity+SDKPose")]
    struct SDKPose {
        fields {
            pub projectionMatrix: crate::LIV::SDK::Unity::SDKMatrix4x4,
            pub localPosition: crate::LIV::SDK::Unity::SDKVector3,
            pub localRotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub verticalFieldOfView: f32,
            pub nearClipPlane: f32,
            pub farClipPlane: f32,
            pub unused0: i32,
            pub unused1: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKPose;
        }
    }
}
