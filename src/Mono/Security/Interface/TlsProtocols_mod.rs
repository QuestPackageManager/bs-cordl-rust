use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+TlsProtocols")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "TlsProtocols")]
    enum TlsProtocols: i32 {
        ClientMask = 2688i32,
        ServerMask = 1344i32,
        Tls10 = 192i32,
        Tls10Client = 128i32,
        Tls10Server = 64i32,
        Tls11 = 768i32,
        Tls11Client = 512i32,
        Tls11Server = 256i32,
        Tls12 = 3072i32,
        Tls12Client = 2048i32,
        Tls12Server = 1024i32,
        Zero = 0i32,
    }
}
