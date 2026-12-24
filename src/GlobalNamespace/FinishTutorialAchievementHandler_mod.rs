use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FinishTutorialAchievementHandler")]
cordl_type! {
    #[il2cpp("", "FinishTutorialAchievementHandler", feature = "FinishTutorialAchievementHandler")]
    class FinishTutorialAchievementHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _tutorialFinishedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _finishTutorialAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
        }
        methods {
            inst fn HandleTutorialFinished();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
