use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ExporterLabel")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ExporterLabel", feature = "Org+BouncyCastle+Crypto+Tls+ExporterLabel")]
    class ExporterLabel: __il::Il2CppObject, contract = ExporterLabel_Methods {
        consts {
            client_EAP_encryption: &'static str = "client EAP encryption";
            client_finished: &'static str = "client finished";
            dtls_srtp: &'static str = "EXTRACTOR-dtls_srtp";
            key_expansion: &'static str = "key expansion";
            master_secret: &'static str = "master secret";
            server_finished: &'static str = "server finished";
            ttls_challenge: &'static str = "ttls challenge";
            ttls_keying_material: &'static str = "ttls keying material";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
