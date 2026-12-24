use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DragAndDropData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DragAndDropData", feature = "UnityEngine+UIElements+DragAndDropData")]
    class DragAndDropData: __il::Il2CppObject, contract = DragAndDropData_Methods {
        fields {
            pub _paths_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            abstract(4) fn GetGenericData(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_source() -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn set_paths(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
