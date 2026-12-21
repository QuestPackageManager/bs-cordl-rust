use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+Revocable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "Revocable", feature = "Org+BouncyCastle+Bcpg+Sig+Revocable")]
    class Revocable: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn BooleanToByteArray(value: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn IsRevocable() -> bool;
            ctor fn New_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool__cordl_bool1(critical: bool, isRevocable: bool);
            inst fn _ctor_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(critical: bool, isRevocable: bool) = ".ctor";
        }
    }
}
