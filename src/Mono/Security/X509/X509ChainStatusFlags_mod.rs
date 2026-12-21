use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509ChainStatusFlags")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509ChainStatusFlags")]
    enum X509ChainStatusFlags: i32 {
        InvalidBasicConstraints = 1024i32,
        NoError = 0i32,
        NotSignatureValid = 8i32,
        NotTimeNested = 2i32,
        NotTimeValid = 1i32,
        PartialChain = 65536i32,
        UntrustedRoot = 32i32,
    }
}
