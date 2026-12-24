use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AchievementSO")]
cordl_type! {
    #[il2cpp("", "AchievementSO", feature = "AchievementSO")]
    class AchievementSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _achievementId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_achievementId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
