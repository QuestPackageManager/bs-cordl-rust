use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BoolSO")]
cordl_type! {
    #[il2cpp("", "BoolSO", feature = "BoolSO")]
    class BoolSO: crate::GlobalNamespace::ObservableVariableSO_1<bool>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
