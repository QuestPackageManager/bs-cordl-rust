use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+CodeAnalysis+MaybeNullWhenAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.CodeAnalysis", "MaybeNullWhenAttribute", feature = "System+Diagnostics+CodeAnalysis+MaybeNullWhenAttribute")]
    class MaybeNullWhenAttribute: crate::System::Attribute {
        fields {
            pub _ReturnValue_k__BackingField: bool,
        }
        methods {
            ctor fn New(returnValue: bool);
            inst fn _ctor(returnValue: bool) = ".ctor";
        }
    }
}
