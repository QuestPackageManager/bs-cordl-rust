use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+SignerUserId")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "SignerUserId", feature = "Org+BouncyCastle+Bcpg+Sig+SignerUserId")]
    class SignerUserId: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            inst fn GetId() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Il2CppString1(critical: bool, userId: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn UserIdToBytes(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_Il2CppString1(critical: bool, userId: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
