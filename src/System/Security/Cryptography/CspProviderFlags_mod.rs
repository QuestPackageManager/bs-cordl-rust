use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CspProviderFlags")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CspProviderFlags")]
    enum CspProviderFlags: i32 {
        CreateEphemeralKey = 128i32,
        NoFlags = 0i32,
        NoPrompt = 64i32,
        UseArchivableKey = 16i32,
        UseDefaultKeyContainer = 2i32,
        UseExistingKey = 8i32,
        UseMachineKeyStore = 1i32,
        UseNonExportableKey = 4i32,
        UseUserProtectedKey = 32i32,
    }
}
