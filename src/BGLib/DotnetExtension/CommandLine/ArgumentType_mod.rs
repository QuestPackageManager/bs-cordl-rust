use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+CommandLine+ArgumentType")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.CommandLine", "ArgumentType")]
    enum ArgumentType: i32 {
        Boolean = 0i32,
        Integer = 3i32,
        IntegerOptional = 4i32,
        String = 1i32,
        StringOptional = 2i32,
    }
}
