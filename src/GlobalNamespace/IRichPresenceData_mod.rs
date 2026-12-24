use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRichPresenceData")]
cordl_type! {
    #[il2cpp("", "IRichPresenceData", feature = "IRichPresenceData")]
    interface IRichPresenceData, contract = IRichPresenceData_Methods {
        methods {
            virtual(0) fn get_apiName() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_localizedDescription() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
