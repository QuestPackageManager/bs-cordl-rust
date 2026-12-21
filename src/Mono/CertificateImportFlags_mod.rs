use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+CertificateImportFlags")]
cordl_type! {
    #[il2cpp("Mono", "CertificateImportFlags")]
    enum CertificateImportFlags: i32 {
        DisableAutomaticFallback = 2i32,
        DisableNativeBackend = 1i32,
        None = 0i32,
    }
}
