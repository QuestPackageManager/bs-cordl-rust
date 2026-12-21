use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Sig+NotationData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Sig", "NotationData", feature = "Org+BouncyCastle+Bcpg+Sig+NotationData")]
    class NotationData: crate::Org::BouncyCastle::Bcpg::SignatureSubpacket {
        consts {
            HeaderFlagLength: i32 = 4i32;
            HeaderNameLength: i32 = 2i32;
            HeaderValueLength: i32 = 2i32;
        }
        methods {
            static fn CreateData(humanReadable: bool, notationName: __il::Gc<__il::Il2CppString>, notationValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetNotationName() -> __il::Gc<__il::Il2CppString>;
            inst fn GetNotationValue() -> __il::Gc<__il::Il2CppString>;
            inst fn GetNotationValueBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString_Il2CppString1(critical: bool, humanReadable: bool, notationName: __il::Gc<__il::Il2CppString>, notationValue: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppArray0(critical: bool, isLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(critical: bool, humanReadable: bool, notationName: __il::Gc<__il::Il2CppString>, notationValue: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_IsHumanReadable() -> bool;
        }
    }
}
