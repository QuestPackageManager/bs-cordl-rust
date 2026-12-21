use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+NavigationEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "NavigationEventBase`1", feature = "UnityEngine+UIElements+NavigationEventBase_1")]
    class NavigationEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, fields_at = 0x64 {
        implements {
            crate::UnityEngine::UIElements::INavigationEvent,
        }
        fields {
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
            pub _deviceType_k__BackingField: crate::UnityEngine::UIElements::NavigationDeviceType,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled_EventModifiers0(modifiers: crate::UnityEngine::EventModifiers) -> T = "GetPooled";
            static fn GetPooled_NavigationDeviceType_EventModifiers1(deviceType: crate::UnityEngine::UIElements::NavigationDeviceType, modifiers: crate::UnityEngine::EventModifiers) -> T = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_altKey() -> bool;
            inst fn get_deviceType() -> crate::UnityEngine::UIElements::NavigationDeviceType;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn get_shiftKey() -> bool;
            inst fn set_deviceType(value: crate::UnityEngine::UIElements::NavigationDeviceType);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
        }
    }
}
