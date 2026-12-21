use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteJumpStartBeatOffsetDropdown")]
cordl_type! {
    #[il2cpp("", "NoteJumpStartBeatOffsetDropdown", feature = "NoteJumpStartBeatOffsetDropdown")]
    class NoteJumpStartBeatOffsetDropdown: crate::GlobalNamespace::ValueDropdownController_1<f32> {
        methods {
            virtual(4) fn GetNamedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<f32, __il::Gc<__il::Il2CppString>>>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
