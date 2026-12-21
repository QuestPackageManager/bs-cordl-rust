use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TooltipAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "TooltipAttribute", feature = "UnityEngine+TooltipAttribute")]
    class TooltipAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub tooltip: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(tooltip: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(tooltip: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
