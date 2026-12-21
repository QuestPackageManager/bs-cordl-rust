use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+MockedPlatform")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "MockedPlatform", feature = "OculusStudios+Platform+Core+MockedPlatform")]
    class MockedPlatform: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatform,
            crate::OculusStudios::Platform::Core::IPlatformInternal,
            crate::System::IDisposable,
        }
        fields {
            pub _entitlements: __il::Gc<crate::OculusStudios::Platform::Core::MockedEntitlements>,
            pub _user: __il::Gc<crate::OculusStudios::Platform::Core::MockedPlatformUser>,
            pub destinationRequestedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn ClearRichPresenceStatus();
            inst fn Dispose();
            inst fn GetAppVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn GetDestination() -> crate::System::ValueTuple_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>;
            ctor fn New();
            inst fn OculusStudios_Platform_Core_IPlatformInternal_InitializeAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "OculusStudios.Platform.Core.IPlatformInternal.InitializeAsync";
            inst fn Reset();
            inst fn SetRichPresenceStatus(status: crate::OculusStudios::Platform::Core::RichPresenceRuntimeInstance);
            inst fn Tick(deltaTime: f32);
            inst fn _ctor() = ".ctor";
            inst fn add_destinationRequestedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>);
            virtual(19) fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            virtual(23) fn get_entitlements() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformEntitlements>;
            virtual(20) fn get_key() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_user() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformUser>;
            virtual(21) fn get_vendor() -> crate::OculusStudios::Platform::Core::Vendor;
            inst fn remove_destinationRequestedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
