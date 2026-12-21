use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Party")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Party", feature = "Oculus+Platform+Models+Party")]
    class Party: __il::Il2CppObject {
        fields {
            pub _cordl_ID: u64,
            pub InvitedUsersOptional: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub InvitedUsers: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub LeaderOptional: __il::Gc<crate::Oculus::Platform::Models::User>,
            pub Leader: __il::Gc<crate::Oculus::Platform::Models::User>,
            pub UsersOptional: __il::Gc<crate::Oculus::Platform::Models::UserList>,
            pub Users: __il::Gc<crate::Oculus::Platform::Models::UserList>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
