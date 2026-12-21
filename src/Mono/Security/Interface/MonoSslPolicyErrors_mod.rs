use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoSslPolicyErrors")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoSslPolicyErrors")]
    enum MonoSslPolicyErrors: i32 {
        None = 0i32,
        RemoteCertificateChainErrors = 4i32,
        RemoteCertificateNameMismatch = 2i32,
        RemoteCertificateNotAvailable = 1i32,
    }
}
