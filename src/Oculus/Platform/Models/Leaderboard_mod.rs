use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Leaderboard")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Leaderboard", feature = "Oculus+Platform+Models+Leaderboard")]
    class Leaderboard: __il::Il2CppObject {
        fields {
            pub ApiName: __il::Gc<__il::Il2CppString>,
            pub DestinationOptional: __il::Gc<crate::Oculus::Platform::Models::Destination>,
            pub Destination: __il::Gc<crate::Oculus::Platform::Models::Destination>,
            pub _cordl_ID: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
