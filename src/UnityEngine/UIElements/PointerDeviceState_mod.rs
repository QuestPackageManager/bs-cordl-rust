use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState", feature = "UnityEngine+UIElements+PointerDeviceState")]
    class PointerDeviceState: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+LocationFlag")]
            pub LocationFlag = crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag;
            #[cfg(feature = "UnityEngine+UIElements+PointerDeviceState+PointerLocation")]
            pub PointerLocation = crate::UnityEngine::UIElements::PointerDeviceState_PointerLocation;
        }
        methods {
            static fn GetPanel(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType) -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            static fn GetPlayerPanelWithSoftPointerCapture(pointerId: i32) -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            static fn GetPointerPosition(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType) -> crate::UnityEngine::Vector2;
            static fn GetPressedButtons(pointerId: i32) -> i32;
            static fn HasAdditionalPressedButtons(pointerId: i32, exceptButtonId: i32) -> bool;
            static fn HasFlagFast(flagSet: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag, flag: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag) -> bool;
            static fn HasLocationFlag(pointerId: i32, contextType: crate::UnityEngine::UIElements::ContextType, flag: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag) -> bool;
            static fn PressButton(pointerId: i32, buttonId: i32);
            static fn ReleaseAllButtons(pointerId: i32);
            static fn ReleaseButton(pointerId: i32, buttonId: i32);
            static fn RemovePanelData(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            static fn SavePointerPosition(pointerId: i32, position: crate::UnityEngine::Vector2, panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, contextType: crate::UnityEngine::UIElements::ContextType);
            static fn SetPlayerPanelWithSoftPointerCapture(pointerId: i32, panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+LocationFlag")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/LocationFlag")]
    enum PointerDeviceState_LocationFlag: i32 {
        None = 0i32,
        OutsidePanel = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerDeviceState+PointerLocation")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerDeviceState/PointerLocation", feature = "UnityEngine+UIElements+PointerDeviceState+PointerLocation")]
    struct PointerDeviceState_PointerLocation {
        fields {
            pub _Position_k__BackingField: crate::UnityEngine::Vector2,
            pub _Panel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IPanel>,
            pub _Flags_k__BackingField: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag,
        }
        methods {
            inst fn SetLocation(position: crate::UnityEngine::Vector2, panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn get_Flags() -> crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag;
            inst fn get_Panel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            inst fn get_Position() -> crate::UnityEngine::Vector2;
            inst fn set_Flags(value: crate::UnityEngine::UIElements::PointerDeviceState_LocationFlag);
            inst fn set_Panel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn set_Position(value: crate::UnityEngine::Vector2);
        }
    }
}
