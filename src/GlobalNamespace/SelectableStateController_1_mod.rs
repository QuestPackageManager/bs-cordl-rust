use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectableStateController_1")]
cordl_type! {
    #[il2cpp("", "SelectableStateController`1", feature = "SelectableStateController_1")]
    class SelectableStateController_1<T>: crate::GlobalNamespace::SelectableStateController, fields_at = 0x34, contract = SelectableStateController_1_Methods, marker = UnityObject {
        fields {
            pub _component: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
