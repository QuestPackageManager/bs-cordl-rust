use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IPlatform")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IPlatform", feature = "OculusStudios+Platform+Core+IPlatform")]
    interface IPlatform, contract = IPlatform_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(11) fn ClearRichPresenceStatus();
            virtual(9) fn GetAppVersion() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn GetDestination() -> crate::System::ValueTuple_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>;
            virtual(7) fn Reset();
            virtual(10) fn SetRichPresenceStatus(status: crate::OculusStudios::Platform::Core::RichPresenceRuntimeInstance);
            virtual(8) fn Tick(deltaTime: f32);
            virtual(5) fn add_destinationRequestedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>);
            virtual(0) fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_entitlements() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformEntitlements>;
            virtual(1) fn get_key() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_user() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformUser>;
            virtual(2) fn get_vendor() -> crate::OculusStudios::Platform::Core::Vendor;
            virtual(6) fn remove_destinationRequestedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
