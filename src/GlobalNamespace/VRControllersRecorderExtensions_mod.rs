use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRControllersRecorderExtensions")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorderExtensions", feature = "VRControllersRecorderExtensions")]
    class VRControllersRecorderExtensions: __il::Il2CppObject {
        methods {
            static fn ToVRControllersRecorderInitData(gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_InitData>;
            static fn ToVRControllersRecorderMode(playmodeOptions: crate::GlobalNamespace::PlaymodeOptions) -> crate::GlobalNamespace::VRControllersRecorder_Mode;
        }
    }
}
