use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+RevocationReason")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "RevocationReason", feature = "Org+BouncyCastle+Bcpg+RevocationReason")]
    class RevocationReason: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn CreateData(reason: crate::Org::BouncyCastle::Bcpg::RevocationReasonTag, description: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn GetRevocationDescription() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn GetRevocationReason() -> crate::Org::BouncyCastle::Bcpg::RevocationReasonTag;
            ctor fn New_RevocationReasonTag_Il2CppString1(isCritical: bool, reason: crate::Org::BouncyCastle::Bcpg::RevocationReasonTag, description: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_Il2CppArray0(isCritical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_RevocationReasonTag_Il2CppString1(isCritical: bool, reason: crate::Org::BouncyCastle::Bcpg::RevocationReasonTag, description: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray0(isCritical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
