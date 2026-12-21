use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentIdAttribute")]
cordl_type! {
    #[il2cpp("", "EnvironmentIdAttribute", feature = "EnvironmentIdAttribute")]
    class EnvironmentIdAttribute: crate::UnityEngine::PropertyAttribute, fields_at = 0x15 {
        fields {
            pub emptyIsAllowed: bool,
            pub emptyExplanation: __il::Gc<__il::Il2CppString>,
            pub filter: crate::GlobalNamespace::EnvironmentIdFilter,
        }
        methods {
            ctor fn New(emptyExplanation: __il::Gc<__il::Il2CppString>, filter: crate::GlobalNamespace::EnvironmentIdFilter);
            inst fn _ctor(emptyExplanation: __il::Gc<__il::Il2CppString>, filter: crate::GlobalNamespace::EnvironmentIdFilter) = ".ctor";
        }
    }
}
