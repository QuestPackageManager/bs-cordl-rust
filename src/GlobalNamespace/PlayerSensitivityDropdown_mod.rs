use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSensitivityDropdown")]
cordl_type! {
    #[il2cpp("", "PlayerSensitivityDropdown", feature = "PlayerSensitivityDropdown")]
    class PlayerSensitivityDropdown: crate::GlobalNamespace::ValueDropdownController_1<crate::GlobalNamespace::PlayerSensitivityFlag>, marker = UnityObject {
        consts {
            kFilterContentRatingAllLocalizationKey: &'static str = "FILTER_CONTENT_RATING_ALL";
        }
        methods {
            virtual(4) fn GetNamedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::PlayerSensitivityFlag, __il::Gc<__il::Il2CppString>>>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
