use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggableAttribute")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggableAttribute", feature = "System+Diagnostics+DebuggableAttribute")]
    class DebuggableAttribute: crate::System::Attribute {
        fields {
            pub m_debuggingModes: crate::System::Diagnostics::DebuggableAttribute_DebuggingModes,
        }
        types {
            #[cfg(feature = "System+Diagnostics+DebuggableAttribute+DebuggingModes")]
            pub DebuggingModes = crate::System::Diagnostics::DebuggableAttribute_DebuggingModes;
        }
        methods {
            ctor fn New(modes: crate::System::Diagnostics::DebuggableAttribute_DebuggingModes);
            inst fn _ctor(modes: crate::System::Diagnostics::DebuggableAttribute_DebuggingModes) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Diagnostics+DebuggableAttribute+DebuggingModes")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DebuggableAttribute/DebuggingModes")]
    enum DebuggableAttribute_DebuggingModes: i32 {
        Default = 1i32,
        DisableOptimizations = 256i32,
        EnableEditAndContinue = 4i32,
        IgnoreSymbolStoreSequencePoints = 2i32,
        None = 0i32,
    }
}
