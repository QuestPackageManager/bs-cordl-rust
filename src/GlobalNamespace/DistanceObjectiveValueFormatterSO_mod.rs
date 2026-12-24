use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DistanceObjectiveValueFormatterSO")]
cordl_type! {
    #[il2cpp("", "DistanceObjectiveValueFormatterSO", feature = "DistanceObjectiveValueFormatterSO")]
    class DistanceObjectiveValueFormatterSO: crate::GlobalNamespace::ObjectiveValueFormatterSO, marker = UnityObject {
        methods {
            virtual(5) fn FormatValue(value: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
