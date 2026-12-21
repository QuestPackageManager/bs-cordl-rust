use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionsListModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions.DataModels", "EnvironmentTrackDefinitionsListModel", feature = "BeatSaber+TrackDefinitions+DataModels+EnvironmentTrackDefinitionsListModel")]
    class EnvironmentTrackDefinitionsListModel: __il::Il2CppObject {
        fields {
            pub _environmentTracksTypeMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, __il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel>>>,
        }
        methods {
            ctor fn New(environmentTrackDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>>>);
            inst fn _ctor(environmentTrackDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::BeatSaber::TrackDefinitions::EnvironmentTracksDefinitionSO>>>) = ".ctor";
            inst fn get_Item(_cordl_type: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>) -> __il::Gc<crate::BeatSaber::TrackDefinitions::DataModels::EnvironmentTrackDefinitionModel>;
        }
    }
}
