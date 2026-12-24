use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ICloudBackground")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ICloudBackground", feature = "UnityEngine+Rendering+ICloudBackground")]
    interface ICloudBackground, contract = ICloudBackground_Methods {
        methods {
            virtual(0) fn IsCloudBackgroundUsable() -> bool;
        }
    }
}
