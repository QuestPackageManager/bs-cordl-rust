use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AttributeUsageAttribute")]
cordl_type! {
    #[il2cpp("System", "AttributeUsageAttribute", feature = "System+AttributeUsageAttribute")]
    class AttributeUsageAttribute: crate::System::Attribute {
        fields {
            pub _attributeTarget: crate::System::AttributeTargets,
            pub _allowMultiple: bool,
            pub _inherited: bool,
        }
        methods {
            ctor fn New(validOn: crate::System::AttributeTargets);
            inst fn _ctor(validOn: crate::System::AttributeTargets) = ".ctor";
            inst fn get_AllowMultiple() -> bool;
            inst fn get_Inherited() -> bool;
            inst fn set_AllowMultiple(value: bool);
            inst fn set_Inherited(value: bool);
        }
    }
}
