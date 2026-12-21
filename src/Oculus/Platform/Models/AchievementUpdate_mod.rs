use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AchievementUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AchievementUpdate", feature = "Oculus+Platform+Models+AchievementUpdate")]
    class AchievementUpdate: __il::Il2CppObject {
        fields {
            pub JustUnlocked: bool,
            pub Name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
