use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+GeneratePropertyBagsForTypesQualifiedWithAttribute")]
cordl_type! {
    #[il2cpp("Unity.Properties", "GeneratePropertyBagsForTypesQualifiedWithAttribute", feature = "Unity+Properties+GeneratePropertyBagsForTypesQualifiedWithAttribute")]
    class GeneratePropertyBagsForTypesQualifiedWithAttribute: crate::System::Attribute {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Options_k__BackingField: crate::Unity::Properties::TypeGenerationOptions,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, options: crate::Unity::Properties::TypeGenerationOptions);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, options: crate::Unity::Properties::TypeGenerationOptions) = ".ctor";
        }
    }
}
