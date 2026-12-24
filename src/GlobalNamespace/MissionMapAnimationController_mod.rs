use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionMapAnimationController")]
cordl_type! {
    #[il2cpp("", "MissionMapAnimationController", feature = "MissionMapAnimationController")]
    class MissionMapAnimationController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionNodesManager: __il::Gc<crate::GlobalNamespace::MissionNodesManager>,
            pub _mapScrollView: __il::Gc<crate::HMUI::ScrollView>,
            pub _startDelay: f32,
            pub _stageAnimationStartDelay: f32,
            pub _missionConnectionAnimationStartDelay: f32,
            pub _missionConnectionAnimationSeparationTime: f32,
            pub _stageAnimationDuration: f32,
            pub _shockwaveEffect: __il::Gc<crate::GlobalNamespace::MenuShockwave>,
        }
        methods {
            ctor fn New();
            inst fn ScrollToTopMostNotClearedMission();
            inst fn UpdateClearedNodeStateCoroutine(lastClearedMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn UpdateMissionMapAfterMissionWasCleared(animated: bool, finishCallback: __il::Gc<crate::System::Action>);
            inst fn UpdateMissionMapCoroutine(lastClearedMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>, finishCallback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn UpdateNodesAndConnectionCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn UpdateStageCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn get_animatedUpdateIsRequired() -> bool;
        }
    }
}
