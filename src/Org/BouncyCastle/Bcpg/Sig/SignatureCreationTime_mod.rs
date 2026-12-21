use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+SignatureCreationTime")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "SignatureCreationTime", feature = "Org+BouncyCastle+Bcpg+Sig+SignatureCreationTime")]
    class SignatureCreationTime: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            inst fn GetTime() -> crate::System::DateTime;
            ctor fn New_DateTime1(critical: bool, date: crate::System::DateTime);
            ctor fn New__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn TimeToBytes(_cordl_time: crate::System::DateTime) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_DateTime1(critical: bool, date: crate::System::DateTime) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
