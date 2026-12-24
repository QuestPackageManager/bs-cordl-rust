use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ListColorController")]
cordl_type! {
    #[il2cpp("", "ListColorController", feature = "ListColorController")]
    class ListColorController: crate::GlobalNamespace::IncDecColorController, contract = ListColorController_Methods, marker = UnityObject {
        fields {
            pub _idx: i32,
            pub _numberOfElements: i32,
        }
        methods {
            abstract(8) fn ApplyValue(idx: i32);
            abstract(9) fn ColorForValue(idx: i32) -> crate::UnityEngine::Color;
            virtual(6) fn DecButtonPressed();
            abstract(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            virtual(5) fn IncButtonPressed();
            ctor fn New();
            inst fn OnEnable();
            inst fn Refresh(applyValue: bool);
            inst fn RefreshUI();
            inst fn _ctor() = ".ctor";
        }
    }
}
