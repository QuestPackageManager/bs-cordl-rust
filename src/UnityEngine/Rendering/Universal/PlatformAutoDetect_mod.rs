use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PlatformAutoDetect")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PlatformAutoDetect", feature = "UnityEngine+Rendering+Universal+PlatformAutoDetect")]
    class PlatformAutoDetect: __il::Il2CppObject {
        methods {
            static fn Initialize();
            static fn IsRunningXRMobile() -> bool;
            static fn ShAutoDetect(mode: crate::UnityEngine::Rendering::Universal::ShEvalMode) -> crate::UnityEngine::Rendering::Universal::ShEvalMode;
            static fn get_isShaderAPIMobileDefined() -> bool;
            static fn get_isSwitch() -> bool;
            static fn get_isXRMobile() -> bool;
            static fn set_isShaderAPIMobileDefined(value: bool);
            static fn set_isSwitch(value: bool);
            static fn set_isXRMobile(value: bool);
        }
    }
}
