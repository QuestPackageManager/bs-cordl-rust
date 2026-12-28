use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeNameFormatFlags")]
cordl_type! {
    #[il2cpp("System", "TypeNameFormatFlags")]
    enum TypeNameFormatFlags: i32 {
        FormatBasic = 0i32,
        FormatNamespace = 1i32,
        FormatFullInst = 2i32,
        FormatAssembly = 4i32,
        FormatSignature = 8i32,
        FormatNoVersion = 16i32,
        FormatAngleBrackets = 64i32,
        FormatStubInfo = 128i32,
        FormatGenericParam = 256i32,
        FormatSerialization = 259i32,
    }
}
