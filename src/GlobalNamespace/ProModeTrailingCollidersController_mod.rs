use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ProModeTrailingCollidersController")]
cordl_type! {
    #[il2cpp("", "ProModeTrailingCollidersController", feature = "ProModeTrailingCollidersController")]
    class ProModeTrailingCollidersController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mainSmallCuttableBySaber: __il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>,
            pub _trailingSmallCuttableBySaberList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BoxCuttableBySaber>>>,
            pub _noteMovement: __il::Gc<crate::GlobalNamespace::NoteMovement>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn HandleNoteDidMoveInJumpPhase();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
