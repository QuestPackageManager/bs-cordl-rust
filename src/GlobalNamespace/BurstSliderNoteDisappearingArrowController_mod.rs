use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BurstSliderNoteDisappearingArrowController")]
cordl_type! {
    #[il2cpp("", "BurstSliderNoteDisappearingArrowController", feature = "BurstSliderNoteDisappearingArrowController")]
    class BurstSliderNoteDisappearingArrowController: crate::GlobalNamespace::DisappearingArrowControllerBase_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>>, marker = UnityObject {
        fields {
            pub _burstSliderNoteController: __il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_gameNoteController() -> __il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>;
        }
    }
}
