use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSpectatingSpotManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerSpectatingSpotManager", feature = "MultiplayerSpectatingSpotManager")]
    class MultiplayerSpectatingSpotManager: __il::Il2CppObject {
        fields {
            pub _spectatingSpots: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>,
            pub _spotIndexBySpot: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>, i32>>,
        }
        methods {
            inst fn GetAdjacentSpot(spectatingSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>, offset: i32) -> __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>;
            inst fn GetIndexBySpot(spectatingSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>) -> i32;
            ctor fn New();
            inst fn RegisterSpectatingSpot(spectatingSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>);
            inst fn SpotOnHasBeenRemoved(spectatingSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>);
            inst fn UpdateIndexBySpotDictionary();
            inst fn _ctor() = ".ctor";
            inst fn get_defaultSpot() -> __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>;
            inst fn get_spectatingSpots() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>;
        }
    }
}
