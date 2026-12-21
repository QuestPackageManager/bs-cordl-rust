use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayAdditionalInformationSetupData")]
cordl_type! {
    #[il2cpp("", "GameplayAdditionalInformationSetupData", feature = "GameplayAdditionalInformationSetupData")]
    class GameplayAdditionalInformationSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub additionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>,
        }
        methods {
            ctor fn New(additionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>);
            inst fn _ctor(additionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>) = ".ctor";
        }
    }
}
