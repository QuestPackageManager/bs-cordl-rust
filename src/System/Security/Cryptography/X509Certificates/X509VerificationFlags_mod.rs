use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509VerificationFlags")]
    enum X509VerificationFlags: i32 {
        AllFlags = 4095i32,
        AllowUnknownCertificateAuthority = 16i32,
        IgnoreCertificateAuthorityRevocationUnknown = 1024i32,
        IgnoreCtlNotTimeValid = 2i32,
        IgnoreCtlSignerRevocationUnknown = 512i32,
        IgnoreEndRevocationUnknown = 256i32,
        IgnoreInvalidBasicConstraints = 8i32,
        IgnoreInvalidName = 64i32,
        IgnoreInvalidPolicy = 128i32,
        IgnoreNotTimeNested = 4i32,
        IgnoreNotTimeValid = 1i32,
        IgnoreRootRevocationUnknown = 2048i32,
        IgnoreWrongUsage = 32i32,
        NoFlag = 0i32,
    }
}
