use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HelpTooltipAttribute")]
cordl_type! {
    #[il2cpp("", "HelpTooltipAttribute", feature = "HelpTooltipAttribute")]
    class HelpTooltipAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub hint: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(hint: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(hint: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
