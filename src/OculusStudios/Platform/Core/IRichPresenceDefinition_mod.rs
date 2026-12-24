use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IRichPresenceDefinition")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IRichPresenceDefinition", feature = "OculusStudios+Platform+Core+IRichPresenceDefinition")]
    interface IRichPresenceDefinition, contract = IRichPresenceDefinition_Methods {
        methods {
            virtual(4) fn CreateRuntime() -> crate::OculusStudios::Platform::Core::RichPresenceRuntimeInstance;
            virtual(1) fn get_activity() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_id() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_imageIdLarge() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_imageIdSmall() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
