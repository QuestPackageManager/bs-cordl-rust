use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IPostProcessComponent")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IPostProcessComponent", feature = "UnityEngine+Rendering+IPostProcessComponent")]
    interface IPostProcessComponent, contract = IPostProcessComponent_Methods {
        methods {
            virtual(0) fn IsActive() -> bool;
            virtual(1) fn IsTileCompatible() -> bool;
        }
    }
}
