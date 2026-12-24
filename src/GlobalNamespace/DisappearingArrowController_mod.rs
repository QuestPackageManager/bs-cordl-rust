use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisappearingArrowController")]
cordl_type! {
    #[il2cpp("", "DisappearingArrowController", feature = "DisappearingArrowController")]
    class DisappearingArrowController: crate::GlobalNamespace::DisappearingArrowControllerBase_1<__il::Gc<crate::GlobalNamespace::GameNoteController>>, marker = UnityObject {
        fields {
            pub _gameNoteController: __il::Gc<crate::GlobalNamespace::GameNoteController>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_gameNoteController() -> __il::Gc<crate::GlobalNamespace::GameNoteController>;
        }
    }
}
