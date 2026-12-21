use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+AsyncMethodBuilderAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "AsyncMethodBuilderAttribute", feature = "System+Runtime+CompilerServices+AsyncMethodBuilderAttribute")]
    class AsyncMethodBuilderAttribute: crate::System::Attribute {
        fields {
            pub _BuilderType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(builderType: __il::Gc<crate::System::Type>);
            inst fn _ctor(builderType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
