use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyDelaySignAttribute")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyDelaySignAttribute", feature = "System+Reflection+AssemblyDelaySignAttribute")]
    class AssemblyDelaySignAttribute: crate::System::Attribute {
        fields {
            pub _DelaySign_k__BackingField: bool,
        }
        methods {
            ctor fn New(delaySign: bool);
            inst fn _ctor(delaySign: bool) = ".ctor";
        }
    }
}
