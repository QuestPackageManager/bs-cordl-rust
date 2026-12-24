use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatSO")]
cordl_type! {
    #[il2cpp("", "FloatSO", feature = "FloatSO")]
    class FloatSO: crate::GlobalNamespace::ObservableVariableSO_1<f32>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
