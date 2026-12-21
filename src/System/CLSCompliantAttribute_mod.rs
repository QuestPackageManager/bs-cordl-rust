use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+CLSCompliantAttribute")]
cordl_type! {
    #[il2cpp("System", "CLSCompliantAttribute", feature = "System+CLSCompliantAttribute")]
    class CLSCompliantAttribute: crate::System::Attribute {
        fields {
            pub _compliant: bool,
        }
        methods {
            ctor fn New(isCompliant: bool);
            inst fn _ctor(isCompliant: bool) = ".ctor";
        }
    }
}
