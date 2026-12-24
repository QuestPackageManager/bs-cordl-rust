use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ListSettingsController")]
cordl_type! {
    #[il2cpp("", "ListSettingsController", feature = "ListSettingsController")]
    class ListSettingsController: crate::GlobalNamespace::IncDecSettingsController, contract = ListSettingsController_Methods, marker = UnityObject {
        fields {
            pub _idx: i32,
            pub _numberOfElements: i32,
        }
        methods {
            abstract(8) fn ApplyValue(idx: i32);
            virtual(6) fn DecButtonPressed();
            abstract(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            virtual(5) fn IncButtonPressed();
            ctor fn New();
            inst fn OnEnable();
            inst fn Refresh(applyValue: bool);
            inst fn RefreshUI();
            abstract(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
