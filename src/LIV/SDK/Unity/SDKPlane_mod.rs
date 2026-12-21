use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKPlane")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKPlane", feature = "LIV+SDK+Unity+SDKPlane")]
    struct SDKPlane {
        fields {
            pub distance: f32,
            pub normal: crate::LIV::SDK::Unity::SDKVector3,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKPlane;
            static fn op_Implicit(v: crate::UnityEngine::Plane) -> crate::LIV::SDK::Unity::SDKPlane;
        }
    }
}
