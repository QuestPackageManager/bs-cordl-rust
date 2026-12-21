use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+PrimaryUserId")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "PrimaryUserId", feature = "Org+BouncyCastle+Bcpg+Sig+PrimaryUserId")]
    class PrimaryUserId: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn BooleanToByteArray(val: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn IsPrimaryUserId() -> bool;
            ctor fn New_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool__cordl_bool1(critical: bool, isPrimaryUserId: bool);
            inst fn _ctor_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(critical: bool, isPrimaryUserId: bool) = ".ctor";
        }
    }
}
