use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLayoutProvider")]
cordl_type! {
    #[il2cpp("", "MultiplayerLayoutProvider", feature = "MultiplayerLayoutProvider")]
    class MultiplayerLayoutProvider: __il::Il2CppObject {
        fields {
            pub _layout_k__BackingField: crate::GlobalNamespace::MultiplayerPlayerLayout,
            pub _activePlayerSpotsCount_k__BackingField: i32,
            pub playersLayoutWasCalculatedEvent: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::MultiplayerPlayerLayout, i32>>,
        }
        methods {
            inst fn CalculateLayout(activePlayersCount: i32) -> crate::GlobalNamespace::MultiplayerPlayerLayout;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_playersLayoutWasCalculatedEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::MultiplayerPlayerLayout, i32>>);
            inst fn get_activePlayerSpotsCount() -> i32;
            inst fn get_layout() -> crate::GlobalNamespace::MultiplayerPlayerLayout;
            inst fn remove_playersLayoutWasCalculatedEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::MultiplayerPlayerLayout, i32>>);
            inst fn set_activePlayerSpotsCount(value: i32);
            inst fn set_layout(value: crate::GlobalNamespace::MultiplayerPlayerLayout);
        }
    }
}
