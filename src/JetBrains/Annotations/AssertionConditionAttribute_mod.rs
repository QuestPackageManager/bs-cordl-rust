use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AssertionConditionAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AssertionConditionAttribute", feature = "JetBrains+Annotations+AssertionConditionAttribute")]
    class AssertionConditionAttribute: crate::System::Attribute {
        fields {
            pub _ConditionType_k__BackingField: crate::JetBrains::Annotations::AssertionConditionType,
        }
        methods {
            ctor fn New(conditionType: crate::JetBrains::Annotations::AssertionConditionType);
            inst fn _ctor(conditionType: crate::JetBrains::Annotations::AssertionConditionType) = ".ctor";
            inst fn get_ConditionType() -> crate::JetBrains::Annotations::AssertionConditionType;
            inst fn set_ConditionType(value: crate::JetBrains::Annotations::AssertionConditionType);
        }
    }
}
