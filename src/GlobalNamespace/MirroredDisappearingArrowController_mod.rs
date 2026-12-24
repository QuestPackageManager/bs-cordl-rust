use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredDisappearingArrowController")]
cordl_type! {
    #[il2cpp("", "MirroredDisappearingArrowController", feature = "MirroredDisappearingArrowController")]
    class MirroredDisappearingArrowController: crate::GlobalNamespace::DisappearingArrowControllerBase_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>, marker = UnityObject {
        fields {
            pub _mirroredGameNoteController: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_gameNoteController() -> __il::Gc<crate::GlobalNamespace::MirroredGameNoteController>;
        }
    }
}
