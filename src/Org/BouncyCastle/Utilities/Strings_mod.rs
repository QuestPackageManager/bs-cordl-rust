use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Strings")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "Strings", feature = "Org+BouncyCastle+Utilities+Strings")]
    class Strings: __il::Il2CppObject, contract = Strings_Methods {
        methods {
            static fn FromAsciiByteArray(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn FromByteArray(bs: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn FromUtf8ByteArray(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn IsOneOf(s: __il::Gc<__il::Il2CppString>, candidates: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            ctor fn New();
            static fn ToAsciiByteArray_Il2CppArray0(cs: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ToAsciiByteArray";
            static fn ToAsciiByteArray_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "ToAsciiByteArray";
            static fn ToByteArray_Il2CppArray0(cs: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ToByteArray";
            static fn ToByteArray_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "ToByteArray";
            static fn ToUpperCase(original: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ToUtf8ByteArray_Il2CppArray0(cs: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ToUtf8ByteArray";
            static fn ToUtf8ByteArray_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "ToUtf8ByteArray";
            inst fn _ctor() = ".ctor";
        }
    }
}
