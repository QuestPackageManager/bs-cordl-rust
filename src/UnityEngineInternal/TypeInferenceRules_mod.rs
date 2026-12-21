use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+TypeInferenceRules")]
cordl_type! {
    #[il2cpp("UnityEngineInternal", "TypeInferenceRules")]
    enum TypeInferenceRules: i32 {
        ArrayOfTypeReferencedByFirstArgument = 2i32,
        TypeOfFirstArgument = 3i32,
        TypeReferencedByFirstArgument = 0i32,
        TypeReferencedBySecondArgument = 1i32,
    }
}
