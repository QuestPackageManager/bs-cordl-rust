use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ComboMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "ComboMissionObjectiveChecker", feature = "ComboMissionObjectiveChecker")]
    class ComboMissionObjectiveChecker: crate::GlobalNamespace::SimpleValueMissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _comboController: __il::Gc<crate::GlobalNamespace::ComboController>,
        }
        methods {
            inst fn HandleComboDidChange(combo: i32);
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
