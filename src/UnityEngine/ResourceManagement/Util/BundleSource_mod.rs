use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+BundleSource")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "BundleSource")]
    enum BundleSource: i32 {
        Cache = 2i32,
        Download = 4i32,
        Local = 1i32,
        None = 0i32,
    }
}
