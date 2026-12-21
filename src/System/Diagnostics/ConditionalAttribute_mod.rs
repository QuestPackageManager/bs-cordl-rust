use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+ConditionalAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "ConditionalAttribute", feature = "System+Diagnostics+ConditionalAttribute")]
    class ConditionalAttribute: crate::System::Attribute {
        fields {
            pub _ConditionString_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(conditionString: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(conditionString: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
