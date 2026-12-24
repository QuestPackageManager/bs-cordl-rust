use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IVolumetricCloud")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IVolumetricCloud", feature = "UnityEngine+Rendering+IVolumetricCloud")]
    interface IVolumetricCloud, contract = IVolumetricCloud_Methods {
        methods {
            virtual(0) fn IsVolumetricCloudUsable() -> bool;
        }
    }
}
