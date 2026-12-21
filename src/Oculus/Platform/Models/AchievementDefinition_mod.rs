use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AchievementDefinition")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AchievementDefinition", feature = "Oculus+Platform+Models+AchievementDefinition")]
    class AchievementDefinition: __il::Il2CppObject {
        fields {
            pub Type: crate::Oculus::Platform::AchievementType,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub BitfieldLength: u32,
            pub Target: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
