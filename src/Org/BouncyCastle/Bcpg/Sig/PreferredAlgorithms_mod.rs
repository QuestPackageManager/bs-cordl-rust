use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+PreferredAlgorithms")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "PreferredAlgorithms", feature = "Org+BouncyCastle+Bcpg+Sig+PreferredAlgorithms")]
    class PreferredAlgorithms: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        methods {
            inst fn GetPreferences() -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn IntToByteArray(v: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray1(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag, critical: bool, preferences: __il::Gc<__il::Il2CppArray<i32>>);
            ctor fn New__cordl_bool_Il2CppArray0(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag, critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_Il2CppArray1(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag, critical: bool, preferences: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray0(_cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag, critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
