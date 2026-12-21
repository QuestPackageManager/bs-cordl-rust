use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKTrackedSpace")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKTrackedSpace", feature = "LIV+SDK+Unity+SDKTrackedSpace")]
    struct SDKTrackedSpace {
        fields {
            pub trackedSpaceWorldPosition: crate::LIV::SDK::Unity::SDKVector3,
            pub trackedSpaceWorldRotation: crate::LIV::SDK::Unity::SDKQuaternion,
            pub trackedSpaceLocalScale: crate::LIV::SDK::Unity::SDKVector3,
            pub trackedSpaceLocalToWorldMatrix: crate::LIV::SDK::Unity::SDKMatrix4x4,
            pub trackedSpaceWorldToLocalMatrix: crate::LIV::SDK::Unity::SDKMatrix4x4,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKTrackedSpace;
        }
    }
}
