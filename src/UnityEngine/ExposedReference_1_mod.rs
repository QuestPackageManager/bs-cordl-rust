use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ExposedReference_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExposedReference`1", feature = "UnityEngine+ExposedReference_1")]
    struct ExposedReference_1<T> {
        fields {
            pub exposedName: crate::UnityEngine::PropertyName,
            pub defaultValue: __il::Gc<crate::UnityEngine::Object>,
        }
        methods {
            inst fn Resolve(resolver: __il::Gc<crate::UnityEngine::IExposedPropertyTable>) -> T;
        }
    }
}
