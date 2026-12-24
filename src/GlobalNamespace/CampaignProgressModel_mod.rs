use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CampaignProgressModel")]
cordl_type! {
    #[il2cpp("", "CampaignProgressModel", feature = "CampaignProgressModel")]
    class CampaignProgressModel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _missionIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _finalMissionId: __il::Gc<__il::Il2CppString>,
            pub _numberOfClearedMissionsDirty: bool,
            pub _numberOfClearedMissions: i32,
        }
        methods {
            inst fn Awake();
            inst fn IsMissionCleared(missionId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsMissionFinal(missionId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsMissionRegistered(missionId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn RegisterMissionId(missionId: __il::Gc<__il::Il2CppString>);
            inst fn SetFinalMissionId(missionId: __il::Gc<__il::Il2CppString>);
            inst fn SetMissionCleared(missionId: __il::Gc<__il::Il2CppString>);
            inst fn UpdateNumberOfClearedMissions() -> i32;
            inst fn WillFinishGameAfterThisMission(missionId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn __SetMissionCleared(missionId: __il::Gc<__il::Il2CppString>, cleared: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_numberOfClearedMissions() -> i32;
        }
    }
}
