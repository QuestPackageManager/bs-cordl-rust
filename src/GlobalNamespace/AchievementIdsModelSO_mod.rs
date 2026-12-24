use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AchievementIdsModelSO")]
cordl_type! {
    #[il2cpp("", "AchievementIdsModelSO", feature = "AchievementIdsModelSO")]
    class AchievementIdsModelSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _achievementsIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::AchievementSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_achievementsIds() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::AchievementSO>>>;
        }
    }
}
