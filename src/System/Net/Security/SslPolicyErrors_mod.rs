use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+SslPolicyErrors")]
cordl_type! {
    #[il2cpp("System.Net.Security", "SslPolicyErrors")]
    enum SslPolicyErrors: i32 {
        None = 0i32,
        RemoteCertificateChainErrors = 4i32,
        RemoteCertificateNameMismatch = 2i32,
        RemoteCertificateNotAvailable = 1i32,
    }
}
