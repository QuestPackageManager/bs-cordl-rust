use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspRequiredAttributeAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspRequiredAttributeAttribute", feature = "JetBrains+Annotations+AspRequiredAttributeAttribute")]
    class AspRequiredAttributeAttribute: crate::System::Attribute {
        fields {
            pub _Attribute_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(attribute: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(attribute: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Attribute() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Attribute(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
