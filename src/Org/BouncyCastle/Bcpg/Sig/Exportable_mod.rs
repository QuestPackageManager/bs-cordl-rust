use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+Exportable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "Exportable", feature = "Org+BouncyCastle+Bcpg+Sig+Exportable")]
    class Exportable: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            static fn BooleanToByteArray(val: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn IsExportable() -> bool;
            ctor fn New_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool__cordl_bool1(critical: bool, isExportable: bool);
            inst fn _ctor_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(critical: bool, isExportable: bool) = ".ctor";
        }
    }
}
