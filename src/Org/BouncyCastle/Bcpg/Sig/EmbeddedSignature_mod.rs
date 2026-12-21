use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+EmbeddedSignature")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "EmbeddedSignature", feature = "Org+BouncyCastle+Bcpg+Sig+EmbeddedSignature")]
    class EmbeddedSignature: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            ctor fn New(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
