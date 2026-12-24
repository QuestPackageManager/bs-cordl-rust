use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPlayerDataModel")]
cordl_type! {
    #[il2cpp("", "IPlayerDataModel", feature = "IPlayerDataModel")]
    interface IPlayerDataModel, contract = IPlayerDataModel_Methods {
        methods {
            virtual(0) fn get_playerData() -> __il::Gc<crate::GlobalNamespace::PlayerData>;
        }
    }
}
