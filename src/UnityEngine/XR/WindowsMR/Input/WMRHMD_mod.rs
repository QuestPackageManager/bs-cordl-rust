use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+WindowsMR+Input+WMRHMD")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.WindowsMR.Input", "WMRHMD", feature = "UnityEngine+XR+WindowsMR+Input+WMRHMD")]
    class WMRHMD: crate::UnityEngine::InputSystem::XR::XRHMD {
        fields {
            pub _userPresence_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_userPresence() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_userPresence(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
