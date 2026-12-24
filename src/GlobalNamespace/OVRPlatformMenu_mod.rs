use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPlatformMenu")]
cordl_type! {
    #[il2cpp("", "OVRPlatformMenu", feature = "OVRPlatformMenu")]
    class OVRPlatformMenu: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub inputCode: crate::GlobalNamespace::OVRInput_RawButton,
            pub shortPressHandler: crate::GlobalNamespace::OVRPlatformMenu_eHandler,
            pub OnShortPress: __il::Gc<crate::System::Func_1<bool>>,
        }
        types {
            #[cfg(feature = "OVRPlatformMenu+eBackButtonAction")]
            pub eBackButtonAction = crate::GlobalNamespace::OVRPlatformMenu_eBackButtonAction;
            #[cfg(feature = "OVRPlatformMenu+eHandler")]
            pub eHandler = crate::GlobalNamespace::OVRPlatformMenu_eHandler;
        }
        methods {
            inst fn Awake();
            inst fn HandleBackButtonState() -> crate::GlobalNamespace::OVRPlatformMenu_eBackButtonAction;
            ctor fn New();
            static fn RetreatOneLevel() -> bool;
            inst fn ShowConfirmQuitMenu();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlatformMenu+eBackButtonAction")]
cordl_type! {
    #[il2cpp("", "OVRPlatformMenu/eBackButtonAction")]
    enum OVRPlatformMenu_eBackButtonAction: i32 {
        NONE = 0i32,
        SHORT_PRESS = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlatformMenu+eHandler")]
cordl_type! {
    #[il2cpp("", "OVRPlatformMenu/eHandler")]
    enum OVRPlatformMenu_eHandler: i32 {
        RetreatOneLevel = 1i32,
        ShowConfirmQuit = 0i32,
    }
}
