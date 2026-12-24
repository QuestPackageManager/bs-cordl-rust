use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IEnvironmentColorProvider")]
cordl_type! {
    #[il2cpp("", "IEnvironmentColorProvider", feature = "IEnvironmentColorProvider")]
    interface IEnvironmentColorProvider, contract = IEnvironmentColorProvider_Methods {
        methods {
            virtual(4) fn add_didChangeColorEvent(value: __il::Gc<crate::System::Action>);
            virtual(0) fn get_environmentColor0() -> crate::UnityEngine::Color;
            virtual(2) fn get_environmentColor0Boost() -> crate::UnityEngine::Color;
            virtual(1) fn get_environmentColor1() -> crate::UnityEngine::Color;
            virtual(3) fn get_environmentColor1Boost() -> crate::UnityEngine::Color;
            virtual(5) fn remove_didChangeColorEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
