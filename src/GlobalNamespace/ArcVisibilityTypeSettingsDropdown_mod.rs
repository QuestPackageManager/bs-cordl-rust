use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ArcVisibilityTypeSettingsDropdown")]
cordl_type! {
    #[il2cpp("", "ArcVisibilityTypeSettingsDropdown", feature = "ArcVisibilityTypeSettingsDropdown")]
    class ArcVisibilityTypeSettingsDropdown: crate::GlobalNamespace::ValueDropdownController_1<crate::GlobalNamespace::ArcVisibilityType> {
        methods {
            virtual(4) fn GetNamedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::ArcVisibilityType, __il::Gc<__il::Il2CppString>>>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
