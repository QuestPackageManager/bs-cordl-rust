use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+OculusPlatform")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "OculusPlatform", feature = "OculusStudios+Platform+Oculus+OculusPlatform")]
    class OculusPlatform: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatform,
            crate::OculusStudios::Platform::Core::IPlatformInternal,
            crate::System::IDisposable,
        }
        fields {
            pub destinationRequestedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>,
            pub logger: __il::Gc<crate::OculusStudios::Platform::Core::IPlatformLogger>,
            pub _user: __il::Gc<crate::OculusStudios::Platform::Oculus::PlatformUser>,
            pub _entitlements: __il::Gc<crate::OculusStudios::Platform::Oculus::Entitlements>,
            pub destinations: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>>>,
            pub lastKnownDestinationId: __il::Gc<__il::Il2CppString>,
            pub lastKnownJoinKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn ClearRichPresenceStatus();
            inst fn Dispose();
            inst fn GetAppVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn GetDestination() -> crate::System::ValueTuple_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>;
            inst fn InitializeUserAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OculusStudios_Platform_Core_IPlatformInternal_InitializeAsync(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "OculusStudios.Platform.Core.IPlatformInternal.InitializeAsync";
            inst fn OnJoinIntent(message: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>>>);
            inst fn Reset();
            inst fn SetRichPresenceStatus(status: crate::OculusStudios::Platform::Core::RichPresenceRuntimeInstance);
            inst fn Tick(deltaTime: f32);
            inst fn _GetDestination_b__26_0(x: __il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>) -> bool = "<GetDestination>b__26_0";
            inst fn _ctor() = ".ctor";
            inst fn add_destinationRequestedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>);
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_entitlements() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformEntitlements>;
            inst fn get_key() -> __il::Gc<__il::Il2CppString>;
            inst fn get_user() -> __il::Gc<crate::OculusStudios::Platform::Core::IPlatformUser>;
            inst fn get_vendor() -> crate::OculusStudios::Platform::Core::Vendor;
            inst fn remove_destinationRequestedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::Platform::Core::IRichPresenceDefinition>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
