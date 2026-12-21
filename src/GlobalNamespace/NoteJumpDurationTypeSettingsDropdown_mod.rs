use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteJumpDurationTypeSettingsDropdown")]
cordl_type! {
    #[il2cpp("", "NoteJumpDurationTypeSettingsDropdown", feature = "NoteJumpDurationTypeSettingsDropdown")]
    class NoteJumpDurationTypeSettingsDropdown: crate::GlobalNamespace::ValueDropdownController_1<crate::GlobalNamespace::NoteJumpDurationTypeSettings> {
        methods {
            virtual(4) fn GetNamedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::NoteJumpDurationTypeSettings, __il::Gc<__il::Il2CppString>>>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
