use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X500DistinguishedNameFlags"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X500DistinguishedNameFlags")]
    enum X500DistinguishedNameFlags: i32 {
        DoNotUsePlusSign = 32i32,
        DoNotUseQuotes = 64i32,
        ForceUTF8Encoding = 16384i32,
        None = 0i32,
        Reversed = 1i32,
        UseCommas = 128i32,
        UseNewLines = 256i32,
        UseSemicolons = 16i32,
        UseT61Encoding = 8192i32,
        UseUTF8Encoding = 4096i32,
    }
}
