use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNode")]
cordl_type! {
    #[il2cpp("", "MissionNode", feature = "MissionNode")]
    class MissionNode: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMissionNode,
        }
        fields {
            pub _missionDataSO: __il::Gc<crate::GlobalNamespace::MissionDataSO>,
            pub _letterPartName: __il::Gc<__il::Il2CppString>,
            pub _numberPartName: i32,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _missionNodeVisualController: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>,
            pub _childNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNode>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_childNodes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNode>>>;
            inst fn get_formattedMissionNodeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_letterPartName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_missionData() -> __il::Gc<crate::GlobalNamespace::MissionDataSO>;
            inst fn get_missionId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_missionNodeVisualController() -> __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>;
            inst fn get_numberPartName() -> i32;
            inst fn get_position() -> crate::UnityEngine::Vector2;
            inst fn get_radius() -> f32;
        }
    }
}
