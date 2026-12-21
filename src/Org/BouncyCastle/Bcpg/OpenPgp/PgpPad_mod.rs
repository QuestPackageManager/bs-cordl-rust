use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpPad")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpPad", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpPad")]
    class PgpPad: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn PadSessionData_Il2CppArray0(sessionInfo: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "PadSessionData";
            static fn PadSessionData__cordl_bool1(sessionInfo: __il::Gc<__il::Il2CppArray<u8>>, obfuscate: bool) -> __il::Gc<__il::Il2CppArray<u8>> = "PadSessionData";
            static fn UnpadSessionData(encoded: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
