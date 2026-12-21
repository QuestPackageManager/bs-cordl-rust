use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AchievementProgress")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AchievementProgress", feature = "Oculus+Platform+Models+AchievementProgress")]
    class AchievementProgress: __il::Il2CppObject {
        fields {
            pub Bitfield: __il::Gc<__il::Il2CppString>,
            pub Count: u64,
            pub IsUnlocked: bool,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub UnlockTime: crate::System::DateTime,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
