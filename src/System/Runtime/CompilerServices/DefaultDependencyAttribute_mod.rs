use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+DefaultDependencyAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "DefaultDependencyAttribute", feature = "System+Runtime+CompilerServices+DefaultDependencyAttribute")]
    class DefaultDependencyAttribute: crate::System::Attribute {
        fields {
            pub loadHint: crate::System::Runtime::CompilerServices::LoadHint,
        }
        methods {
            ctor fn New(loadHintArgument: crate::System::Runtime::CompilerServices::LoadHint);
            inst fn _ctor(loadHintArgument: crate::System::Runtime::CompilerServices::LoadHint) = ".ctor";
        }
    }
}
