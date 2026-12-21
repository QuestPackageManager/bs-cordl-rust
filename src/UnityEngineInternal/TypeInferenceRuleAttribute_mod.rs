use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+TypeInferenceRuleAttribute")]
cordl_type! {
    #[il2cpp("UnityEngineInternal", "TypeInferenceRuleAttribute", feature = "UnityEngineInternal+TypeInferenceRuleAttribute")]
    class TypeInferenceRuleAttribute: crate::System::Attribute {
        fields {
            pub _rule: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString1(rule: __il::Gc<__il::Il2CppString>);
            ctor fn New_TypeInferenceRules0(rule: crate::UnityEngineInternal::TypeInferenceRules);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString1(rule: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_TypeInferenceRules0(rule: crate::UnityEngineInternal::TypeInferenceRules) = ".ctor";
        }
    }
}
