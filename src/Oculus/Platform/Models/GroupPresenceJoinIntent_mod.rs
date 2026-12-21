use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+GroupPresenceJoinIntent")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "GroupPresenceJoinIntent", feature = "Oculus+Platform+Models+GroupPresenceJoinIntent")]
    class GroupPresenceJoinIntent: __il::Il2CppObject {
        fields {
            pub DeeplinkMessage: __il::Gc<__il::Il2CppString>,
            pub DestinationApiName: __il::Gc<__il::Il2CppString>,
            pub LobbySessionId: __il::Gc<__il::Il2CppString>,
            pub MatchSessionId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
