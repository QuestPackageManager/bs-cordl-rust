use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PlatformAutoDetect")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PlatformAutoDetect", feature = "UnityEngine+Rendering+Universal+PlatformAutoDetect")]
    class PlatformAutoDetect: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+PlatformAutoDetect+PlatformDetectionCache")]
            pub PlatformDetectionCache = crate::UnityEngine::Rendering::Universal::PlatformAutoDetect_PlatformDetectionCache;
        }
        methods {
            static fn Initialize();
            static fn IsRunningXRMobile() -> bool;
            static fn ShAutoDetect(mode: crate::UnityEngine::Rendering::Universal::ShEvalMode) -> crate::UnityEngine::Rendering::Universal::ShEvalMode;
            static fn get_isRunningOnPowerVRGPU() -> bool;
            static fn get_isShaderAPIMobileDefined() -> bool;
            static fn get_isSwitch() -> bool;
            static fn get_isSwitch2() -> bool;
            static fn get_isXRMobile() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PlatformAutoDetect+PlatformDetectionCache"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PlatformAutoDetect/PlatformDetectionCache", feature = "UnityEngine+Rendering+Universal+PlatformAutoDetect+PlatformDetectionCache")]
    class PlatformAutoDetect_PlatformDetectionCache: __il::Il2CppObject {
        fields {
            pub isXRMobile: bool,
            pub isShaderAPIMobileDefined: bool,
            pub isSwitch: bool,
            pub isSwitch2: bool,
            pub isRunningOnPowerVRGPU: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
