use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreObjectiveValueFormatterSO")]
cordl_type! {
    #[il2cpp("", "ScoreObjectiveValueFormatterSO", feature = "ScoreObjectiveValueFormatterSO")]
    class ScoreObjectiveValueFormatterSO: crate::GlobalNamespace::ObjectiveValueFormatterSO, marker = UnityObject {
        methods {
            virtual(5) fn FormatValue(value: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
