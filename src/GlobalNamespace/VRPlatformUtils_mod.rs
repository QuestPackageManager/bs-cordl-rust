use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRPlatformUtils")]
cordl_type! {
    #[il2cpp("", "VRPlatformUtils", feature = "VRPlatformUtils")]
    class VRPlatformUtils: __il::Il2CppObject {
        consts {
            kMenuButtonLeftHand: &'static str = "OpenXRPrimaryButtonLeftHand";
            kMenuButtonOculusTouch: &'static str = "MenuButtonOculusTouch";
            kMenuButtonRightHand: &'static str = "OpenXRPrimaryButtonRightHand";
        }
        methods {
            static fn GetAnyJoystickMaxAxisDefaultImplementation(vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>) -> crate::UnityEngine::Vector2;
            static fn GetMenuButtonDefaultImplementation() -> bool;
            static fn GetMenuButtonDownDefaultImplementation() -> bool;
        }
    }
}
