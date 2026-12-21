use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ApplicationInvite")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ApplicationInvite", feature = "Oculus+Platform+Models+ApplicationInvite")]
    class ApplicationInvite: __il::Il2CppObject {
        fields {
            pub DestinationOptional: __il::Gc<crate::Oculus::Platform::Models::Destination>,
            pub Destination: __il::Gc<crate::Oculus::Platform::Models::Destination>,
            pub _cordl_ID: u64,
            pub IsActive: bool,
            pub LobbySessionId: __il::Gc<__il::Il2CppString>,
            pub MatchSessionId: __il::Gc<__il::Il2CppString>,
            pub RecipientOptional: __il::Gc<crate::Oculus::Platform::Models::User>,
            pub Recipient: __il::Gc<crate::Oculus::Platform::Models::User>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
