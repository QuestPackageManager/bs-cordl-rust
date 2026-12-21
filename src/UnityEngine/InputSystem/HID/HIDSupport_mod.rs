use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDSupport", feature = "UnityEngine+InputSystem+HID+HIDSupport")]
    class HIDSupport: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+HID+HIDSupport+HIDPageUsage")]
            pub HIDPageUsage = crate::UnityEngine::InputSystem::HID::HIDSupport_HIDPageUsage;
        }
        methods {
            static fn Initialize();
            static fn get_supportedHIDUsages() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::HID::HIDSupport_HIDPageUsage>;
            static fn set_supportedHIDUsages(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::HID::HIDSupport_HIDPageUsage>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HID+HIDSupport+HIDPageUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.HID", "HIDSupport/HIDPageUsage", feature = "UnityEngine+InputSystem+HID+HIDSupport+HIDPageUsage")]
    struct HIDSupport_HIDPageUsage {
        fields {
            pub page: crate::UnityEngine::InputSystem::HID::HID_UsagePage,
            pub usage: i32,
        }
        methods {
            inst fn _ctor_HID_GenericDesktop1(usage: crate::UnityEngine::InputSystem::HID::HID_GenericDesktop) = ".ctor";
            inst fn _ctor_HID_UsagePage_i32_0(page: crate::UnityEngine::InputSystem::HID::HID_UsagePage, usage: i32) = ".ctor";
        }
    }
}
