use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PartyUpdateNotification")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PartyUpdateNotification", feature = "Oculus+Platform+Models+PartyUpdateNotification")]
    class PartyUpdateNotification: __il::Il2CppObject {
        fields {
            pub Action: crate::Oculus::Platform::PartyUpdateAction,
            pub PartyId: u64,
            pub SenderId: u64,
            pub UpdateTimestamp: __il::Gc<__il::Il2CppString>,
            pub UserAlias: __il::Gc<__il::Il2CppString>,
            pub UserId: u64,
            pub UserName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
