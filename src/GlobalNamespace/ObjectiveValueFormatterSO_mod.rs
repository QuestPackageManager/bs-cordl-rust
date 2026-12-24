use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObjectiveValueFormatterSO")]
cordl_type! {
    #[il2cpp("", "ObjectiveValueFormatterSO", feature = "ObjectiveValueFormatterSO")]
    class ObjectiveValueFormatterSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        methods {
            virtual(5) fn FormatValue(value: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
