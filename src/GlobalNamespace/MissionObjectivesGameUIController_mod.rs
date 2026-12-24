use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectivesGameUIController")]
cordl_type! {
    #[il2cpp("", "MissionObjectivesGameUIController", feature = "MissionObjectivesGameUIController")]
    class MissionObjectivesGameUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionObjectiveGameUIViewPrefab: __il::Gc<crate::GlobalNamespace::MissionObjectiveGameUIView>,
            pub _separator: f32,
            pub _elementWidth: f32,
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _missionObjectiveGameUIViews: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveGameUIView>>>,
        }
        methods {
            inst fn CreateUIElements();
            inst fn HandleMissionObjectiveCheckersManagerObjectivesListDidChange();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
