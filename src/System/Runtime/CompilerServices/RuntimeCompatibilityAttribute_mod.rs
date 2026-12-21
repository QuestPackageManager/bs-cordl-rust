use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+RuntimeCompatibilityAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "RuntimeCompatibilityAttribute", feature = "System+Runtime+CompilerServices+RuntimeCompatibilityAttribute")]
    class RuntimeCompatibilityAttribute: crate::System::Attribute {
        fields {
            pub _WrapNonExceptionThrows_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_WrapNonExceptionThrows(value: bool);
        }
    }
}
