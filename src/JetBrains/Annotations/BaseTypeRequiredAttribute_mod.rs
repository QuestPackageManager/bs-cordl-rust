use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+BaseTypeRequiredAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "BaseTypeRequiredAttribute", feature = "JetBrains+Annotations+BaseTypeRequiredAttribute")]
    class BaseTypeRequiredAttribute: crate::System::Attribute {
        fields {
            pub _BaseType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(baseType: __il::Gc<crate::System::Type>);
            inst fn _ctor(baseType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_BaseType() -> __il::Gc<crate::System::Type>;
            inst fn set_BaseType(value: __il::Gc<crate::System::Type>);
        }
    }
}
