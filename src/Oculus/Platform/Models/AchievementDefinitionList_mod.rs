use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AchievementDefinitionList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AchievementDefinitionList", feature = "Oculus+Platform+Models+AchievementDefinitionList")]
    class AchievementDefinitionList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::AchievementDefinition>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
