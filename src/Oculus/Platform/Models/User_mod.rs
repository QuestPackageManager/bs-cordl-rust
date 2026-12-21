use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+User")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "User", feature = "Oculus+Platform+Models+User")]
    class User: __il::Il2CppObject {
        fields {
            pub DisplayName: __il::Gc<__il::Il2CppString>,
            pub _cordl_ID: u64,
            pub ImageURL: __il::Gc<__il::Il2CppString>,
            pub ManagedInfoOptional: __il::Gc<crate::Oculus::Platform::Models::ManagedInfo>,
            pub ManagedInfo: __il::Gc<crate::Oculus::Platform::Models::ManagedInfo>,
            pub OculusID: __il::Gc<__il::Il2CppString>,
            pub Presence: __il::Gc<__il::Il2CppString>,
            pub PresenceDeeplinkMessage: __il::Gc<__il::Il2CppString>,
            pub PresenceDestinationApiName: __il::Gc<__il::Il2CppString>,
            pub PresenceLobbySessionId: __il::Gc<__il::Il2CppString>,
            pub PresenceMatchSessionId: __il::Gc<__il::Il2CppString>,
            pub PresenceStatus: crate::Oculus::Platform::UserPresenceStatus,
            pub SmallImageUrl: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
