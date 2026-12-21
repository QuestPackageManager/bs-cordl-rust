use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+DefaultDllImportSearchPathsAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "DefaultDllImportSearchPathsAttribute", feature = "System+Runtime+InteropServices+DefaultDllImportSearchPathsAttribute")]
    class DefaultDllImportSearchPathsAttribute: crate::System::Attribute {
        fields {
            pub _paths: crate::System::Runtime::InteropServices::DllImportSearchPath,
        }
        methods {
            ctor fn New(paths: crate::System::Runtime::InteropServices::DllImportSearchPath);
            inst fn _ctor(paths: crate::System::Runtime::InteropServices::DllImportSearchPath) = ".ctor";
        }
    }
}
