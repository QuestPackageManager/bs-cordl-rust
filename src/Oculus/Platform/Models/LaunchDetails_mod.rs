use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LaunchDetails")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LaunchDetails", feature = "Oculus+Platform+Models+LaunchDetails")]
    class LaunchDetails: __il::Il2CppObject {
        fields {
            pub DeeplinkMessage: __il::Gc<__il::Il2CppString>,
            pub DestinationApiName: __il::Gc<__il::Il2CppString>,
            pub LaunchSource: __il::Gc<__il::Il2CppString>,
            pub LaunchType: crate::Oculus::Platform::LaunchType,
            pub LobbySessionID: __il::Gc<__il::Il2CppString>,
            pub MatchSessionID: __il::Gc<__il::Il2CppString>,
            pub TrackingID: __il::Gc<__il::Il2CppString>,
            pub UsersOptional: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub Users: __il::Gc<crate::Oculus::Platform::Models::UserList>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
