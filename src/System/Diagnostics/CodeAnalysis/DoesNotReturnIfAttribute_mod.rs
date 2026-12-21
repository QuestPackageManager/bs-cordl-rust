use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+CodeAnalysis+DoesNotReturnIfAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics.CodeAnalysis", "DoesNotReturnIfAttribute", feature = "System+Diagnostics+CodeAnalysis+DoesNotReturnIfAttribute")]
    class DoesNotReturnIfAttribute: crate::System::Attribute {
        fields {
            pub _ParameterValue_k__BackingField: bool,
        }
        methods {
            ctor fn New(parameterValue: bool);
            inst fn _ctor(parameterValue: bool) = ".ctor";
            inst fn get_ParameterValue() -> bool;
        }
    }
}
