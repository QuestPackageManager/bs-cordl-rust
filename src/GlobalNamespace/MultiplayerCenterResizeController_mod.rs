use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerCenterResizeController")]
cordl_type! {
    #[il2cpp("", "MultiplayerCenterResizeController", feature = "MultiplayerCenterResizeController")]
    class MultiplayerCenterResizeController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _platformWidth: f32,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub edgeDistanceFromCenterWasCalculatedEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _isEdgeDistanceFromCenterCalculated_k__BackingField: bool,
            pub _edgeDistanceFromCenter_k__BackingField: f32,
        }
        methods {
            inst fn HandlePlayersLayoutWasCalculated(layout: crate::GlobalNamespace::MultiplayerPlayerLayout, numberOfPlayers: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_edgeDistanceFromCenterWasCalculatedEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_edgeDistanceFromCenter() -> f32;
            inst fn get_isEdgeDistanceFromCenterCalculated() -> bool;
            inst fn remove_edgeDistanceFromCenterWasCalculatedEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn set_edgeDistanceFromCenter(value: f32);
            inst fn set_isEdgeDistanceFromCenterCalculated(value: bool);
        }
    }
}
