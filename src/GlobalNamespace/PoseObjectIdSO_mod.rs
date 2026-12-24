use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PoseObjectIdSO")]
cordl_type! {
    #[il2cpp("", "PoseObjectIdSO", feature = "PoseObjectIdSO")]
    class PoseObjectIdSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _serializedId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
