use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+PlatformUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "PlatformUtilities", feature = "UnityEngine+ResourceManagement+Util+PlatformUtilities")]
    class PlatformUtilities: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn PlatformUsesMultiThreading(platform: crate::UnityEngine::RuntimePlatform) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
