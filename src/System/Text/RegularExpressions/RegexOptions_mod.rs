use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexOptions")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexOptions")]
    enum RegexOptions: i32 {
        Compiled = 8i32,
        CultureInvariant = 512i32,
        ECMAScript = 256i32,
        ExplicitCapture = 4i32,
        IgnoreCase = 1i32,
        IgnorePatternWhitespace = 32i32,
        Multiline = 2i32,
        None = 0i32,
        RightToLeft = 64i32,
        Singleline = 16i32,
    }
}
