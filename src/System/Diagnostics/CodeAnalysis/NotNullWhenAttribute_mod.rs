use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+CodeAnalysis+NotNullWhenAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.CodeAnalysis", "NotNullWhenAttribute", feature = "System+Diagnostics+CodeAnalysis+NotNullWhenAttribute")]
    class NotNullWhenAttribute: crate::System::Attribute {
        fields {
            pub _ReturnValue_k__BackingField: bool,
        }
        methods {
            ctor fn New(returnValue: bool);
            inst fn _ctor(returnValue: bool) = ".ctor";
        }
    }
}
